use std::{
    path::PathBuf,
    sync::{Arc, LazyLock, RwLock},
};

use clap::{Parser, Subcommand, ValueEnum};
use owo_colors::{OwoColorize, Style};
use ql_core::{InstanceKind, LAUNCHER_VERSION_NAME, WEBSITE, err, flags};

use crate::{
    cli::helpers::render_row, config::LauncherConfig, menu_renderer::GITHUB,
    state::populate_middleware_clients,
};

mod account;
mod command;
mod helpers;

#[derive(Parser)]
#[cfg_attr(target_os = "windows", command(name = ".\\dragon_launcher.exe"))]
#[cfg_attr(not(target_os = "windows"), command(name = "./dragon_launcher"))]
#[command(version = LAUNCHER_VERSION_NAME)]
#[command(long_about = long_about())]
#[command(author = "AHMADDRAGON")]
struct Cli {
    #[clap(subcommand)]
    command: Option<QSubCommand>,
    /// Some systems mistakenly pass this. It's unused though.
    #[arg(long, hide = true)]
    no_sandbox: Option<bool>,
    #[arg(long)]
    no_redact_info: bool,
    #[arg(long)]
    #[arg(help = "Enable experimental server manager (create, delete and host local servers)")]
    enable_server_manager: bool,
    #[arg(long)]
    #[arg(help = "Enable experimental MultiMC import feature (in create instance screen)")]
    enable_mmc_import: bool,
    #[arg(short, long)]
    #[arg(help = "Operate on servers, not instances")]
    #[arg(hide = true)]
    server: bool,
    #[arg(short, long)]
    #[arg(help = "Log more information, useful for debugging")]
    verbose: bool,
    #[arg(
        long,
        help = "Use the given directory as the launcher directory instead of the default"
    )]
    dir: Option<PathBuf>,
    #[arg(
        long,
        help = "Install DragonLauncher to the local user folder and create Desktop/Start Menu shortcuts"
    )]
    install: bool,
    #[arg(long, hide = true)]
    refresh_shortcuts: bool,
    #[arg(long, hide = true)]
    post_update: bool,
}

#[derive(Subcommand)]
enum QSubCommand {
    #[command(about = "Creates a new Minecraft instance")]
    Create {
        #[arg(help = "Version of Minecraft to download")]
        version: String,
        #[arg(help = "Name for the new instance")]
        instance_name: String,
        #[arg(short, long)]
        #[arg(help = "Skips downloading game assets (sound/music) to speed up downloads")]
        skip_assets: bool,
    },
    #[command(about = "Launches an instance")]
    Launch {
        instance_name: Arc<str>,
        #[arg(help = "Username to play with")]
        username: String,

        // Used by shortcuts, do not break
        #[arg(short, long, short_alias = 'a')]
        #[arg(help = "Whether to use a logged in account of the given username (if any)")]
        use_account: bool,
        // Used by shortcuts
        #[arg(long)]
        show_progress: bool,
        // Used by shortcuts
        #[arg(long)]
        #[arg(help = "microsoft/elyby/littleskin")]
        account_type: Option<String>,
    },
    #[command(about = "Cleans temporary files (see `clean --help`)")]
    Clean {
        #[arg(value_enum, value_delimiter = ',')]
        kinds: Vec<CleanType>,
    },
    #[command(aliases = ["list", "list-instances"], short_flag = 'l')]
    #[command(about = "Lists installed instances")]
    ListInstalled {
        #[arg(help = "One or more of: name, version, loader (default: name)")]
        properties: Option<Vec<String>>,
    },
    #[command(about = "Deletes the specified instance")]
    Delete {
        instance_name: String,
        #[arg(short, long)]
        #[arg(help = "Forces deletion without confirmation. DANGEROUS")]
        force: bool,
    },
    #[clap(subcommand)]
    #[clap(alias = "loaders")]
    Loader(QLoader),
    #[command(about = "Lists downloadable versions", short_flag = 'a')]
    ListAvailableVersions,
}

#[derive(ValueEnum, Clone, Debug)]
enum CleanType {
    Assets,
    Libraries,
    Logs,
    Downloads,
    Java,
}

#[derive(Subcommand)]
#[command(
    about = "Manages mod loaders",
    long_about = r"Install, uninstall and look up mod loaders.

Supported loaders: Fabric, Forge, Quilt, NeoForge, Paper, OptiFine
(case-insensitive)"
)]
enum QLoader {
    #[command(about = "Installs the specified loader")]
    #[command(long_about = r"Installs the specified loader

Supported loaders: Fabric, Forge, Quilt, NeoForge, Paper, OptiFine
(case-insensitive)")]
    Install {
        #[arg(help = "Loader to install: Fabric, Forge, Quilt, NeoForge, Paper, OptiFine")]
        loader: String,
        #[arg(help = "Instance to install the loader into")]
        instance: String,
        #[arg(help = "Path to the OptiFine installer jar (only needed for OptiFine)")]
        more: Option<String>,
        #[arg(long, help = "Specific loader version to install (default: latest)")]
        version: Option<String>,
    },
    Uninstall {
        #[arg(help = "Instance to remove the loader from")]
        instance: String,
    },
    #[command(about = "Info about the currently-installed loader")]
    Info {
        #[arg(help = "Instance to inspect")]
        instance: String,
    },
}

pub static EXPERIMENTAL_SERVERS: LazyLock<RwLock<bool>> = LazyLock::new(|| RwLock::new(false));
pub static EXPERIMENTAL_MMC_IMPORT: LazyLock<RwLock<bool>> = LazyLock::new(|| RwLock::new(false));
pub static POST_UPDATE: LazyLock<RwLock<bool>> = LazyLock::new(|| RwLock::new(false));

fn long_about() -> String {
    format!(
        r"
DragonLauncher: A simple, powerful Minecraft launcher

Website: {WEBSITE}
Github : {GITHUB}"
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PrintCmd {
    Name,
    Version,
    Loader,
}

/// Prints the "intro" to the screen
/// consisting of the **ASCII art logo**, as well as
/// **stylized text saying `DragonLauncher`**
///
/// The actual data is `include_str!()`ed from
/// - `assets/ascii/icon.txt` for the ASCII art
/// - `assets/ascii/text.txt` for the text logo
///
/// The other files in `assets/ascii` are unused.
fn print_intro() {
    const LOGO: &str = include_str!("../../../assets/ascii/icon.txt");
    const LOGO_WIDTH: u16 = 30;

    let text = get_right_text();

    let Some((terminal_size::Width(width), _)) = terminal_size::terminal_size() else {
        return;
    };

    let draw_contents = &[
        (
            LOGO.to_owned(),
            Some(Style::new().truecolor(249, 115, 22).bold()),
        ),
        (text.clone(), None),
    ];

    // If we got enough space for both side-by-side
    if let Some(res) = render_row(width, draw_contents, false) {
        println!("{res}");
    } else {
        if width >= LOGO_WIDTH {
            // Screen only large enough for Logo, not text
            println!("{}", LOGO.truecolor(249, 115, 22).bold());
        }
        println!(
            " {} {}\n",
            "DragonLauncher".truecolor(253, 186, 116).bold(),
            LAUNCHER_VERSION_NAME.truecolor(249, 115, 22)
        );
    }
}

fn get_right_text() -> String {
    const TEXT: &str = include_str!("../../../assets/ascii/text.txt");

    let message = format!(
        r"{TEXT}
 {}
 {}
 {}

 For a list of commands type
 {help}",
        "A simple, powerful Minecraft launcher".green().bold(),
        "This window shows debug info;".bright_black(),
        "feel free to ignore it".bright_black(),
        help = "./dragon_launcher --help".yellow()
    );

    message
}

pub fn start_cli(is_dir_err: bool, launcher_dir: &mut Option<PathBuf>) {
    let cli = Cli::parse();
    flags::redact_sensitive_info_set(|| !cli.no_redact_info);
    flags::log_verbose_set(|| cli.verbose);

    // Recover from a poisoned lock instead of panicking at startup.
    *EXPERIMENTAL_SERVERS
        .write()
        .unwrap_or_else(|err| err.into_inner()) = cli.enable_server_manager;
    *EXPERIMENTAL_MMC_IMPORT
        .write()
        .unwrap_or_else(|err| err.into_inner()) = cli.enable_mmc_import;
    *POST_UPDATE.write().unwrap_or_else(|err| err.into_inner()) = cli.post_update;

    if cli.refresh_shortcuts {
        if let Ok(rt) = tokio::runtime::Runtime::new() {
            rt.block_on(crate::self_install::sync_existing_shortcuts());
        }
        std::process::exit(0);
    }

    if cli.install {
        let code = match tokio::runtime::Runtime::new() {
            Ok(rt) => match rt.block_on(crate::self_install::install_self(true, true)) {
                Ok(path) => {
                    println!("DragonLauncher installed at {}", path.display());
                    0
                }
                Err(e) => {
                    err!("Installation failed: {e}");
                    1
                }
            },
            Err(e) => {
                err!("Could not create runtime: {e}");
                1
            }
        };
        std::process::exit(code);
    }

    if let Some(p) = &cli.dir {
        *launcher_dir = Some(p.clone());
        // Safety: Other threads will not write to this right now
        unsafe { std::env::set_var("QLDIR", p) };
    }

    let kind = if cli.server {
        InstanceKind::Server
    } else {
        InstanceKind::Client
    };

    if let Some(subcommand) = cli.command {
        if is_dir_err && cli.dir.is_none() {
            std::process::exit(1);
        }
        let runtime = match tokio::runtime::Runtime::new() {
            Ok(runtime) => runtime,
            Err(err) => {
                err!("Could not create async runtime: {err}");
                std::process::exit(1);
            }
        };

        let config = LauncherConfig::load_s().unwrap_or_default();
        populate_middleware_clients(config.do_cache);

        match subcommand {
            QSubCommand::Create {
                instance_name,
                version,
                skip_assets,
            } => {
                quit(runtime.block_on(command::create_instance(
                    instance_name,
                    version,
                    skip_assets,
                    kind,
                )));
            }
            QSubCommand::Launch {
                instance_name,
                username,
                use_account,
                show_progress,
                account_type,
            } => {
                let res = runtime.block_on(command::launch_instance(
                    &instance_name,
                    username,
                    use_account,
                    kind,
                    show_progress,
                    account_type.as_deref(),
                ));
                std::process::exit(if let Err(err) = res {
                    err!("{err}");
                    if show_progress {
                        let err = err.to_string();
                        show_notification(
                            "Error launching game",
                            err.strip_prefix("while launching game:\n").unwrap_or(&err),
                        );
                    }
                    1
                } else {
                    0
                });
            }

            QSubCommand::ListAvailableVersions => {
                quit(command::list_available_versions(kind));
            }
            QSubCommand::Delete {
                instance_name,
                force,
            } => quit(command::delete_instance(&instance_name, force, kind)),
            QSubCommand::Clean { kinds } => quit(runtime.block_on(command::clean_cache(kinds))),
            QSubCommand::ListInstalled { properties } => {
                quit(command::list_instances(properties.as_deref(), kind));
            }
            QSubCommand::Loader(cmd) => {
                quit(runtime.block_on(command::loader(cmd, kind)));
            }
        }
    } else {
        print_intro();
    }
}

fn show_notification(title: &str, body: &str) {
    #[cfg(not(target_os = "macos"))]
    {
        _ = notify_rust::Notification::new()
            .summary(title)
            .body(body)
            .show();
    }
    #[cfg(target_os = "macos")]
    {
        _ = std::process::Command::new("osascript")
            .args([
                "-e",
                &format!("display notification {body:?} with title {title:?}"),
                "-e",
                "delay 5",
            ])
            .spawn();
    }
}

fn quit(res: Result<(), Box<dyn std::error::Error + 'static>>) {
    std::process::exit(if let Err(err) = res {
        err!("{err}");
        1
    } else {
        0
    });
}
