/*
DragonLauncher — modified fork of QuantumLauncher
Modified by AHMADDRAGON, 2026-12-09. MADE WITH AHMADDRAGON.
Original QuantumLauncher Copyright (C) 2026 Mrmayman & Contributors

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program.  If not, see <http://www.gnu.org/licenses/>.
*/

#![doc = include_str!("../../README.md")]
#![windows_subsystem = "windows"]
#![allow(clippy::doc_markdown)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::cast_precision_loss)]

use std::{borrow::Cow, time::Duration};

use config::LauncherConfig;
use futures::StreamExt;
use iced::{Settings, Task};
use owo_colors::OwoColorize;
use state::{Launcher, Message, get_entries, populate_middleware_clients};

use ql_core::{
    InstanceKind, IntoStringError, JsonFileError, LAUNCHER_DIR, constants::OS_NAME, err,
    file_utils, info, pt,
};

use crate::{
    menu_renderer::FONT_DEFAULT,
    state::{CustomJarState, LauncherSettingsMessage, State},
};

/// The CLI interface of the launcher.
mod cli;
/// Launcher configuration (global).
mod config;
/// Definitions of certain icons (like Download,
/// Play, Settings and so on) as `iced::widget`.
mod icons;
/// All the main structs and enums used in the launcher.
mod state;

/// Code to handle all [`Message`]'s coming from
/// user interaction.
///
/// This and the [`view`] module together form
/// the Model-View-Controller pattern.
mod update;
/// Code to manage the rendering of menus overall
/// (this invokes [`menu_renderer`]).
///
/// This and the [`update`] module together form
/// the Model-View-Controller pattern.
mod view;

/// Code to render the specific menus
/// (called by [`view`]).
mod menu_renderer;

/// Checking/installing app updates
#[cfg(feature = "auto_update")]
mod launcher_update;
/// Handles `mclo.gs` log uploads
mod mclog_upload;
/// Child functions of the
/// [`Launcher::update`] function.
mod message_handler;
/// Handlers for "child messages".
///
/// The [`Message`] enum is split into
/// categories (like `Message::Account(AccountMessage::*)`).
///
/// This module has functions for handling each of
/// these "child messages".
mod message_update;
/// Stylesheet definitions (launcher themes)
mod stylesheet;
/// Code to tick every frame
mod tick;

const LAUNCHER_ICON: &[u8] = include_bytes!("../../assets/icon/dragon_logo.ico");

impl Launcher {
    fn new(
        is_new_user: bool,
        config: Result<LauncherConfig, JsonFileError>,
    ) -> (Self, Task<Message>) {
        #[cfg(feature = "auto_update")]
        let task_check_updates = {
            let should_check = if let Ok(c) = &config {
                c.should_update_check()
            } else {
                true
            };
            if should_check {
                Task::perform(
                    async move { launcher_update::check().await.strerr() },
                    Message::UpdateCheckResult,
                )
            } else {
                Task::none()
            }
        };
        #[cfg(not(feature = "auto_update"))]
        let task_check_updates = Task::none();

        let should_cleanup = config.as_ref().is_ok_and(LauncherConfig::should_cleanup);

        let task_auto_cleanup = if should_cleanup {
            Task::perform(ql_core::clean::all(), Message::CoreAutoCleanupDone)
        } else {
            Task::none()
        };

        // Logs are cleaned on every startup, unless the weekly cleanup (which
        // also handles logs) is about to run.
        let task_clean_logs = if should_cleanup {
            Task::none()
        } else {
            Task::perform(ql_core::clean::dir(LAUNCHER_DIR.join("logs")), |n| {
                Message::CoreCleanComplete(n.strerr())
            })
        };

        let mut launcher =
            Launcher::load_new(is_new_user, config).unwrap_or_else(Launcher::with_error);
        // let mut launcher = Launcher::with_error("test");

        // Version-upgrade migration (sync disk work) deferred from
        // boot; see `Launcher::migration_from`.
        let task_migration = match &launcher.migration_from {
            Some(version) => {
                let version = version.clone();
                Task::perform(async move { state::run_migration(version).await }, |()| {
                    Message::Nothing
                })
            }
            None => Task::none(),
        };

        let task_load_notes = if let (Some(instance), State::Launch(menu)) =
            (launcher.selected_instance.clone(), &mut launcher.state)
        {
            menu.reload_notes(instance)
        } else {
            Task::none()
        };

        let presence_task = if launcher.config.c_rpc_enabled() {
            launcher.start_discord_ipc_run()
        } else {
            Task::none()
        };

        populate_middleware_clients(launcher.config.do_cache);

        (
            launcher,
            Task::batch([
                task_check_updates,
                Task::perform(get_entries(InstanceKind::Client), Message::CoreListLoaded),
                Task::perform(get_entries(InstanceKind::Server), Message::CoreListLoaded),
                task_load_notes,
                presence_task,
                task_auto_cleanup,
                task_clean_logs,
                task_migration,
                CustomJarState::load(),
            ]),
        )
    }

    #[allow(clippy::unused_self)]
    fn subscription(&self) -> iced::Subscription<Message> {
        // Clamp the fps so `1000 / fps` can never become 0ms
        // (busy-loop) — e.g. from a hand-edited config with a huge
        // `idle_fps`, the UI slider itself only goes up to 20.
        let tick_ms = (1000 / self.tick_interval().clamp(1, 250)).max(1);
        let tick = iced::time::every(Duration::from_millis(tick_ms)).map(|_| Message::CoreTick);
        let events = iced::event::listen_with(|a, b, _| Some(Message::CoreEvent(a, b)));

        let theme = iced::Subscription::run(|| {
            let stream: std::pin::Pin<Box<dyn futures::Stream<Item = Message> + Send>> =
                match dark_light::stream() {
                    Ok(s) => {
                        Box::pin(s.map(|n| LauncherSettingsMessage::LoadedSystemTheme(n).into()))
                    }
                    Err(_) => Box::pin(futures::stream::empty()),
                };
            stream
        });

        iced::Subscription::batch(vec![
            tick, events,
            theme,
            // Useful for performance profiling
            // iced::window::frames().map(|_| Message::Nothing),
        ])
    }

    fn theme(&self) -> stylesheet::styles::LauncherTheme {
        self.theme.clone()
    }

    fn scale_factor(&self) -> f64 {
        self.config.ui_scale.unwrap_or(1.0).max(0.05)
    }
}

const DEBUG_LOG_BUTTON_HEIGHT: f32 = 16.0;

const WINDOW_HEIGHT: f32 = 680.0;
const WINDOW_WIDTH: f32 = 1120.0;

fn main() {
    #[cfg(target_os = "windows")]
    attach_to_console();
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if should_migrate() {
        do_migration();
    }

    let is_new_user = file_utils::is_new_user();
    // let is_new_user = true; // Uncomment to test the intro screen.

    let (mut launcher_dir, is_dir_err) = load_launcher_dir();

    cli::start_cli(is_dir_err, &mut launcher_dir);

    info!(no_log, "Starting up the launcher... (OS: {OS_NAME})");
    if let Some(dir) = &launcher_dir {
        pt!(
            no_log,
            "{}",
            dir.to_string_lossy().bright_black().underline()
        );
    }

    let icon = load_icon();
    let config = load_config(launcher_dir.is_some());

    // Read window settings by reference instead of cloning the
    // whole config just for this.
    let (decorations, (width, height)) = match config.as_ref() {
        Ok(c) => (c.uses_system_decorations(), c.c_window_size()),
        Err(_) => {
            let c = LauncherConfig::default();
            (c.uses_system_decorations(), c.c_window_size())
        }
    };

    let app = iced::application("DragonLauncher", Launcher::update, Launcher::view)
        .subscription(Launcher::subscription)
        .scale_factor(Launcher::scale_factor)
        .theme(Launcher::theme)
        .settings(Settings {
            id: Some("io.github.AHMADDRAGON.DragonLauncher".to_owned()),
            fonts: load_fonts(),
            default_font: FONT_DEFAULT,
            antialiasing: config
                .as_ref()
                .ok()
                .and_then(|n| n.ui_antialiasing)
                .unwrap_or(true),
            ..Default::default()
        })
        .window(iced::window::Settings {
            icon,
            exit_on_close_request: false,
            size: iced::Size { width, height },
            min_size: Some(iced::Size {
                width: 760.0,
                height: 500.0,
            }),
            decorations,
            transparent: true,
            platform_specific: iced::window::settings::PlatformSpecific {
                #[cfg(any(target_os = "linux", target_os = "freebsd"))]
                application_id: "io.github.AHMADDRAGON.DragonLauncher".to_owned(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run_with(move || Launcher::new(is_new_user, config));

    // Don't panic if the window/GPU/display can't be initialized;
    // report and exit instead of crashing with a backtrace.
    if let Err(err) = app {
        eprintln!("Failed to start DragonLauncher: {err}");
    }
}

fn load_launcher_dir() -> (Option<std::path::PathBuf>, bool) {
    let launcher_dir_res = file_utils::get_launcher_dir();
    let mut launcher_dir = None;
    let is_dir_err = match launcher_dir_res {
        Ok(n) => {
            launcher_dir = Some(n);
            false
        }
        Err(err) => {
            err!("Couldn't get launcher dir: {err}");
            true
        }
    };
    (launcher_dir, is_dir_err)
}

fn load_config(dir_is_ok: bool) -> Result<LauncherConfig, JsonFileError> {
    if let Some(cfg) = dir_is_ok.then(LauncherConfig::load_s) {
        cfg
    } else {
        Err(JsonFileError::Io(ql_core::IoError::LauncherDirNotFound))
    }
}

fn load_icon() -> Option<iced::window::Icon> {
    match iced::window::icon::from_file_data(LAUNCHER_ICON, None) {
        Ok(n) => Some(n),
        Err(err) => {
            err!(no_log, "Couldn't load launcher icon! (bug detected): {err}");
            None
        }
    }
}

fn load_fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        include_bytes!("../../assets/fonts/Inter-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/password_asterisks/password-asterisks.ttf")
            .as_slice()
            .into(),
        include_bytes!("../../assets/fonts/icons.ttf")
            .as_slice()
            .into(),
    ]
}

/// Tweaks Windows terminal behaviour so that:
///
/// - If launcher is opened from terminal,
///   it shows output in terminal
/// - If it's opened normally from GUI,
///   no terminal window pops up
///
/// Basically Linux-default behavior.
#[cfg(windows)]
fn attach_to_console() {
    use windows::Win32::System::Console::ATTACH_PARENT_PROCESS;
    use windows::Win32::System::Console::AttachConsole;

    unsafe {
        // No one cares if it fails. Ignore the `Result<()>`
        _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn should_migrate() -> bool {
    let Some(legacy_dir) = file_utils::migration_legacy_launcher_dir() else {
        return false;
    };

    // Already migrated or haven't run the launcher before migration
    // Don't load the config for no reason
    if legacy_dir.is_symlink() || !legacy_dir.exists() {
        return false;
    }

    let Some(new_dir) = file_utils::migration_launcher_dir() else {
        eprintln!("Failed to get new directory");
        return false;
    };

    if new_dir.join("config.json").exists() {
        eprintln!("Skipping migration: target config exists");
        false
    } else if legacy_dir == new_dir {
        eprintln!("Skipping migration: same directory");
        false
    } else {
        true
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn do_migration() {
    // Can't use `info!` for logs,
    // since that runs get_logs_dir which lazy allocates LAUNCHER_DIR
    // which creates the new_dir and that would fail the migration
    println!("Running migration");
    if let Some(legacy_dir) = file_utils::migration_legacy_launcher_dir()
        && let Some(new_dir) = file_utils::migration_launcher_dir()
    {
        if let Err(e) = std::fs::rename(&legacy_dir, &new_dir) {
            eprintln!("Migration failed: {e}");
        } else if let Err(e) = file_utils::create_symlink(&new_dir, &legacy_dir) {
            eprintln!("Migration successful but couldn't create symlink to the legacy dir: {e}");
        } else {
            println!(
                "Migration successful!\nYour launcher files are now in ~/.local/share/DragonLauncher"
            );
        }
    }
}
