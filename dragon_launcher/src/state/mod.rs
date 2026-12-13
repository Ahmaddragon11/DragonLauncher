use std::{
    collections::HashSet,
    fmt::Display,
    path::Path,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver},
    },
};

use filthy_rich::PresenceClient;
use iced::Task;
use notify::Watcher;
use ql_auth::ms::CLIENT_ID;
use ql_core::{
    GenericProgress, Instance, InstanceKind, IntoIoError, IntoStringError, IoError, JsonFileError,
    LAUNCHER_CACHE_DIR, LAUNCHER_DIR, LAUNCHER_VERSION_NAME, LaunchedProcess, Progress, err,
    file_utils::{self, exists},
    read_log::LogLine,
    request::{CLIENT, build_middleware},
};
use tokio::process::ChildStdin;

use crate::{
    config::{LauncherConfig, SIDEBAR_WIDTH},
    message_update::PresenceConnectionState,
    stylesheet::styles::LauncherTheme,
};

mod accounts;
mod images;
mod instance_store;
mod menu;
mod message;
pub mod mods_library;
pub use accounts::AccountState;
pub use images::ImageState;
pub use instance_store::InstanceStore;
pub use menu::*;
pub use message::*;

pub const ADD_JAR_NAME: &str = "+ Add JAR";
pub const REMOVE_JAR_NAME: &str = "- Remove Selected";
pub const OPEN_FOLDER_JAR_NAME: &str = "> Open Folder";
pub const NONE_JAR_NAME: &str = "(None)";

type Res<T = ()> = Result<T, String>;

pub struct InstanceLog {
    pub log: Vec<String>,
    pub has_crashed: bool,
    pub command: String,
}

pub struct Launcher {
    pub state: State,
    /// An info message to show the next time the launch screen is opened.
    pub pending_info_message: Option<InfoMessage>,
    pub selected_instance: Option<Instance>,
    pub config: LauncherConfig,
    pub theme: LauncherTheme,
    pub images: ImageState,

    pub is_log_open: bool,
    pub log_scroll: isize,
    pub tick_timer: usize,
    pub is_launching_game: bool,

    pub discord_ipc_client: Option<PresenceClient>,
    pub discord_connection_state: Arc<Mutex<PresenceConnectionState>>,

    pub java_recv: Option<ProgressBar<GenericProgress>>,
    /// Progress for libraries being redownloaded while launching.
    pub library_recv: Option<ProgressBar<GenericProgress>>,
    pub custom_jar: Option<CustomJarState>,
    /// See [`AutoSaveKind`]
    pub autosave: HashSet<AutoSaveKind>,
    /// Serialized launcher config as of the last save (or load).
    /// Lets the tick skip redundant `config.json` writes when nothing
    /// actually changed, including for the settings mutations that
    /// don't clear the [`AutoSaveKind::LauncherConfig`] flag.
    pub launcher_config_snapshot: Option<String>,
    /// Same idea for the edit-instance config, keyed by instance so
    /// switching instances can't produce a false "unchanged" hit.
    pub instance_config_snapshot: Option<(Instance, String)>,
    /// Config version found at startup when it differs from the
    /// current one; the (potentially slow) migration is deferred to
    /// an async task in `Launcher::new` instead of blocking boot.
    pub migration_from: Option<String>,

    pub accounts: AccountState,

    pub instances: InstanceStore,

    pub window_state: WindowState,
    pub keys_pressed: HashSet<iced::keyboard::Key>,
    pub modifiers_pressed: iced::keyboard::Modifiers,
    #[cfg(feature = "auto_update")]
    pub update_state: LauncherUpdateState,
    pub manual_update_check: bool,
    /// Instance copied to clipboard for right-click / toolbar Paste into any folder.
    pub instance_clipboard: Option<Instance>,
    /// Target sidebar placement for a newly duplicated/pasted instance once the list refreshes.
    pub pending_instance_placement: Option<(
        String,
        InstanceKind,
        Option<crate::config::sidebar::FolderId>,
        Option<Instance>,
    )>,
    /// Splash screen timer shown briefly on startup.
    pub splash_started: Option<std::time::Instant>,
}

#[cfg(feature = "auto_update")]
#[derive(Debug, Clone, Default)]
pub enum LauncherUpdateState {
    #[default]
    Idle,
    Checking,
    Downloading {
        tag: String,
        asset_size: u64,
        release_url: String,
    },
    ReadyToInstall(crate::launcher_update::StagedUpdate),
    InstallOnExit(crate::launcher_update::StagedUpdate),
    Failed {
        tag: String,
        error: String,
        release_url: String,
    },
}

/// Used to temporarily "block" auto-saving something,
/// or indicate it was already saved.
///
/// On the [`Launcher`] struct,
///
/// - Use `self.autosave.remove(n)`
///   to indicate a change was made
/// - Use `self.autosave.insert(n)`
///   to indicate it was saved, and doesn't need saving again
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum AutoSaveKind {
    LauncherConfig,
    InstanceConfig,
    Jarmods,
}

pub struct WindowState {
    pub size: (f32, f32),
    pub mouse_pos: (f32, f32),
    pub is_maximized: bool,
}

pub struct CustomJarState {
    pub choices: Vec<String>,
    pub watcher: FsWatcher,
}

impl CustomJarState {
    pub fn load() -> Task<Message> {
        Task::perform(load_custom_jars(), |n| {
            EditInstanceMessage::CustomJarLoaded(n.strerr()).into()
        })
    }
}

pub struct FsWatcher {
    recv: Receiver<notify::Event>,
    _watcher: notify::RecommendedWatcher,
    /// Count of (non-bogus) events delivered by the `notify` callback.
    /// Incremented *after* the event is queued on the channel, so
    /// `events != consumed` always implies a queued event exists.
    /// This lets `peek_changed` test for pending changes without
    /// draining the channel (used to throttle/coalesce reloads).
    events: Arc<std::sync::atomic::AtomicU64>,
    /// Value of `events` last consumed by `has_changed`.
    consumed: std::sync::atomic::AtomicU64,
}

impl FsWatcher {
    pub fn new<P: AsRef<Path>>(path: P) -> notify::Result<FsWatcher> {
        let (tx, recv) = mpsc::channel();
        let events = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let cb_events = events.clone();

        // `notify` runs callbacks in its own thread.
        let mut watcher: notify::RecommendedWatcher =
            notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(event) = res {
                if let notify::EventKind::Access(notify::event::AccessKind::Open(
                    notify::event::AccessMode::Any,
                )) = event.kind
                {
                    let a = &event.attrs;
                    if a.tracker().is_none()
                        && a.flag().is_none()
                        && a.info().is_none()
                        && a.source().is_none()
                    {
                        // Bogus spam event (filtered here, in the
                        // callback, so it never counts as a change)
                        // TODO: Test on Windows and macOS
                        // (tested on Linux)
                        return;
                    }
                }
                if tx.send(event).is_ok() {
                    cb_events.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                }
            }
        })?;
        let path = path.as_ref();
        watcher.watch(path, notify::RecursiveMode::NonRecursive)?;

        Ok(FsWatcher {
            recv,
            _watcher: watcher,
            events,
            consumed: std::sync::atomic::AtomicU64::new(0),
        })
    }

    /// Drains pending events; returns true if any arrived since the
    /// last call. Events arriving during the drain may leave the
    /// counter ahead of `consumed`, causing one extra `true` next
    /// call — the safe direction (an extra reload, never a lost one).
    pub fn has_changed(&self) -> bool {
        use std::sync::atomic::Ordering;
        let seen = self.events.load(Ordering::SeqCst);
        if seen == self.consumed.load(Ordering::SeqCst) {
            return false;
        }
        while self.recv.try_recv().is_ok() {}
        self.consumed.store(seen, Ordering::SeqCst);
        true
    }

    /// Like [`Self::has_changed`] but without draining: pending
    /// events stay queued for a later `has_changed` call.
    pub fn peek_changed(&self) -> bool {
        use std::sync::atomic::Ordering;
        self.events.load(Ordering::SeqCst) != self.consumed.load(Ordering::SeqCst)
    }
}

pub struct GameProcess {
    pub child: LaunchedProcess,
    pub receiver: Option<Receiver<LogLine>>,
    pub server_input: Option<(ChildStdin, bool)>,
}

impl Launcher {
    pub fn load_new(
        is_new_user: bool,
        config: Result<LauncherConfig, JsonFileError>,
    ) -> Result<Self, JsonFileError> {
        if let Err(err) = file_utils::get_launcher_dir() {
            err!("Could not get launcher dir (This is a bug):");
            return Ok(Self::with_error(format!(
                "Could not get launcher dir: {err}"
            )));
        }

        let mut config = config?;
        let theme = config.c_theme();
        let (window_width, window_height) = config.c_window_size();

        let mut launch = MenuLaunch::new(None, config.c_language() == "ar");
        launch.resize_sidebar(SIDEBAR_WIDTH);
        let launch = State::Launch(Box::new(launch));

        let launcher_config_snapshot = serde_json::to_string(&config).ok();

        // The version field was added in 0.3
        let version = config.version.as_deref().unwrap_or("0.3.0");

        // Defer the migration (sync `remove_dir_all` on disk) to a
        // task started in `Launcher::new`; it used to block startup.
        let mut migration_from = None;
        let state = if is_new_user {
            State::Welcome(MenuWelcome::P1InitialScreen)
        } else if version == LAUNCHER_VERSION_NAME {
            launch
        } else {
            migration_from = Some(version.to_owned());
            config.version = Some(LAUNCHER_VERSION_NAME.to_owned());
            State::ChangeLog
        };

        let accounts = AccountState::load_from_config(&mut config);

        let persistent = config.c_persistent();
        let selected_instance = persistent
            .selected_instance
            .as_ref()
            .filter(|_| persistent.selected_remembered)
            .map(|n| {
                Instance::new(
                    n,
                    persistent
                        .selected_instance_kind
                        .unwrap_or(ql_core::InstanceKind::Client),
                )
            });

        Ok(Self {
            selected_instance,
            state,
            pending_info_message: None,
            config,
            theme,
            accounts,

            launcher_config_snapshot,
            instance_config_snapshot: None,
            migration_from,

            window_state: WindowState {
                size: (window_width, window_height),
                mouse_pos: (0.0, 0.0),
                is_maximized: false,
            },

            instances: InstanceStore::default(),
            java_recv: None,
            library_recv: None,
            custom_jar: None,

            keys_pressed: HashSet::new(),

            is_log_open: false,
            is_launching_game: false,

            discord_ipc_client: None,
            discord_connection_state: Arc::new(Mutex::new(PresenceConnectionState::Uninitialized)),

            log_scroll: 0,
            tick_timer: 0,

            autosave: HashSet::new(),
            images: ImageState::default(),
            modifiers_pressed: iced::keyboard::Modifiers::empty(),
            #[cfg(feature = "auto_update")]
            update_state: LauncherUpdateState::Idle,
            manual_update_check: false,
            instance_clipboard: None,
            pending_instance_placement: None,
            splash_started: Some(std::time::Instant::now()),
        })
    }

    pub fn with_error(error: impl Display) -> Self {
        let error = error.to_string();
        let launcher_dir = if error.contains("Could not get launcher dir") {
            None
        } else {
            Some(LAUNCHER_DIR.clone())
        };

        let (config, theme) = launcher_dir
            .as_ref()
            .and_then(|_| {
                match LauncherConfig::load_s().map(|n| {
                    let theme = n.c_theme();
                    (n, theme)
                }) {
                    Ok(n) => Some(n),
                    Err(err) => {
                        err!("Error loading config: {err}");
                        None
                    }
                }
            })
            .unwrap_or((LauncherConfig::default(), LauncherTheme::default()));

        let (window_width, window_height) = config.c_window_size();
        let launcher_config_snapshot = serde_json::to_string(&config).ok();

        Self {
            config,
            theme,

            launcher_config_snapshot,
            instance_config_snapshot: None,
            migration_from: None,

            state: State::Error { error },
            pending_info_message: None,

            java_recv: None,
            library_recv: None,
            instances: InstanceStore::default(),
            selected_instance: None,
            custom_jar: None,

            is_log_open: false,
            is_launching_game: false,

            log_scroll: 0,
            tick_timer: 0,

            discord_ipc_client: None,
            discord_connection_state: Arc::new(Mutex::new(PresenceConnectionState::Uninitialized)),

            accounts: AccountState::empty(),
            keys_pressed: HashSet::new(),

            images: ImageState::default(),
            window_state: WindowState {
                size: (window_width, window_height),
                mouse_pos: (0.0, 0.0),
                is_maximized: false,
            },
            autosave: HashSet::new(),
            modifiers_pressed: iced::keyboard::Modifiers::empty(),
            #[cfg(feature = "auto_update")]
            update_state: LauncherUpdateState::Idle,
            manual_update_check: false,
            instance_clipboard: None,
            pending_instance_placement: None,
            splash_started: None,
        }
    }

    pub fn instance(&self) -> &Instance {
        self.selected_instance.as_ref().unwrap()
    }

    #[allow(clippy::needless_pass_by_value)]
    pub fn set_error(&mut self, error: impl ToString) {
        let error = error.to_string().replace(CLIENT_ID, "[CLIENT ID]");
        err!("{error}");
        self.state = State::Error { error }
    }

    pub fn go_to_main_menu(&mut self, message: Option<InfoMessage>) -> Task<Message> {
        let message = message.or_else(|| self.pending_info_message.take());
        let mut menu_launch = MenuLaunch::new(message, self.config.c_language() == "ar");
        menu_launch.resize_sidebar(SIDEBAR_WIDTH);
        let t = if let Some(inst) = &self.selected_instance {
            menu_launch.reload_notes(inst.clone())
        } else {
            Task::none()
        };
        self.state = State::Launch(Box::new(menu_launch));

        t
    }
}

pub fn populate_middleware_clients(do_cache: bool) {
    CLIENT.get_or_init(|| build_middleware(LAUNCHER_CACHE_DIR.to_path_buf(), do_cache));
}

pub async fn get_entries(kind: InstanceKind) -> Res<(Vec<String>, InstanceKind)> {
    let dir_path = kind.get_root_directory();
    if !exists(&dir_path).await {
        tokio::fs::create_dir_all(&dir_path)
            .await
            .path(&dir_path)
            .strerr()?;
        return Ok((Vec::new(), kind));
    }

    Ok((
        file_utils::read_filenames_from_dir(&dir_path)
            .await
            .strerr()?
            .into_iter()
            .filter(|n| !n.is_file)
            .map(|n| n.name)
            .collect(),
        kind,
    ))
}

pub struct ProgressBar<T: Progress> {
    pub num: f32,
    pub message: Option<String>,
    pub receiver: Receiver<T>,
    pub progress: T,
}

impl<T: Default + Progress> ProgressBar<T> {
    pub fn with_recv(receiver: Receiver<T>) -> Self {
        Self {
            num: 0.0,
            message: None,
            receiver,
            progress: T::default(),
        }
    }

    pub fn with_recv_and_msg(receiver: Receiver<T>, msg: String) -> Self {
        Self {
            num: 0.0,
            message: Some(msg),
            receiver,
            progress: T::default(),
        }
    }
}

impl<T: Progress> ProgressBar<T> {
    pub fn tick(&mut self) -> bool {
        let mut has_ticked = false;
        while let Ok(progress) = self.receiver.try_recv() {
            self.num = progress.get_num();
            self.message = progress.get_message();
            self.progress = progress;
            has_ticked = true;
        }
        has_ticked
    }
}

pub async fn load_custom_jars() -> Result<Vec<String>, IoError> {
    let names = file_utils::read_filenames_from_dir(LAUNCHER_DIR.join("custom_jars")).await?;
    let mut list: Vec<String> = names
        .into_iter()
        .filter(|n| n.is_file)
        .map(|n| n.name)
        .collect();

    list.insert(0, NONE_JAR_NAME.to_owned());
    list.push(ADD_JAR_NAME.to_owned());
    list.push(REMOVE_JAR_NAME.to_owned());
    list.push(OPEN_FOLDER_JAR_NAME.to_owned());

    Ok(list)
}

/// Runs the sync disk migration off the UI thread (see
/// [`Launcher::migration_from`], consumed in `Launcher::new`).
pub async fn run_migration(version: String) {
    match tokio::task::spawn_blocking(move || migration(&version)).await {
        Ok(Ok(())) => {}
        Ok(Err(err)) => err!(no_log, "{err}"),
        Err(err) => err!(no_log, "Migration task failed: {err}"),
    }
}

fn migration(version: &str) -> Result<(), String> {
    fn ver(major: u64, minor: u64, patch: u64) -> semver::Version {
        semver::Version {
            major,
            minor,
            patch,
            pre: semver::Prerelease::default(),
            build: semver::BuildMetadata::default(),
        }
    }

    let version = version.strip_prefix("v").unwrap_or(version);
    let version = semver::Version::parse(version).strerr()?;

    if version <= ver(0, 4, 2) && (cfg!(target_os = "windows") || cfg!(target_os = "macos")) {
        // Mojang sneakily updated their Java 8 to fix certs.
        // Let's redownload it.
        let java_dir = LAUNCHER_DIR.join("java_installs/java_8");
        if java_dir.is_dir() {
            std::fs::remove_dir_all(&java_dir)
                .path(&java_dir)
                .strerr()?;
        }
    }

    if version <= ver(0, 5, 1) {
        // Cache is now stored in new place
        _ = std::fs::remove_dir_all(LAUNCHER_DIR.join("downloads/cache"));
    }

    Ok(())
}
