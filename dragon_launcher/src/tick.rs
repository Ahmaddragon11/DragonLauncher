use iced::{Rectangle, Task};
use ql_core::{
    Instance, IntoIoError, IntoJsonError, IntoStringError, JsonFileError, err,
    json::InstanceConfigJson,
};
use ql_mod_manager::store::ModIndex;

use crate::state::{
    AutoSaveKind, EditInstanceMessage, FsWatcher, InstallModsMessage, LaunchModal, LaunchTab,
    Launcher, ManageJarModsMessage, ManageModsMessage, MenuCreateInstance, MenuEditMods,
    MenuExportInstance, MenuInstallFabric, MenuInstallOptifine, MenuLaunch, MenuLoginMS,
    MenuModsDownload, MenuRecommendedMods, Message, State,
};
use crate::{config::SIDEBAR_WIDTH, state::InfoMessage};

impl Launcher {
    pub fn tick(&mut self) -> Task<Message> {
        match &mut self.state {
            State::Launch(_) => {
                if let Some(receiver) = &mut self.java_recv
                    && receiver.tick()
                {
                    self.state = State::InstallJava;
                    return Task::none();
                }

                if let Some(receiver) = &mut self.library_recv {
                    receiver.tick();
                }

                let mut tasks = Vec::new();

                // Only clone the edit config when a save is actually
                // due (dirty flag cleared by an edit, or the periodic
                // backstop gate below). Previously it was cloned on
                // every tick while the Edit tab was open. The periodic
                // gate must stay: a few config mutations (performance
                // presets, post-load normalization) don't clear the
                // dirty flag. `autosave_instance_config` suppresses
                // the disk write when the serialized config is
                // unchanged since the last save.
                let in_edit_tab = matches!(&self.state, State::Launch(menu)
                    if menu.tab == LaunchTab::Edit && menu.edit_instance.is_some());
                if in_edit_tab
                    && (self.autosave.insert(AutoSaveKind::InstanceConfig)
                        || self.tick_timer.is_multiple_of(5))
                    && let State::Launch(launch_menu) = &self.state
                    && let Some(edit) = &launch_menu.edit_instance
                {
                    let config = edit.config.clone();
                    self.autosave_instance_config(config, &mut tasks);
                }

                if let State::Launch(menu) = &self.state {
                    self.tick_sidebar_auto_scroll(menu, &mut tasks);
                }
                self.autosave_launcher_config();

                return Task::batch(tasks);
            }
            State::Create(menu) => {
                menu.tick();
                self.autosave_launcher_config();
            }
            State::EditMods(menu) => {
                // No selected instance (e.g. unselected/deleted while
                // this screen is open): skip this tick instead of
                // panicking on `unwrap`.
                let Some(instance) = self.selected_instance.as_ref() else {
                    return Task::none();
                };
                return menu.tick(instance, self.tick_timer);
            }
            State::InstallFabric(menu) => {
                if let MenuInstallFabric::Loaded {
                    progress: Some(progress),
                    ..
                } = menu
                {
                    progress.tick();
                }
            }
            State::InstallForge(menu) => {
                menu.forge_progress.tick();
                if menu.java_progress.tick() {
                    menu.is_java_getting_installed = true;
                }
            }
            #[cfg(feature = "auto_update")]
            State::UpdateFound(menu) => {
                if let Some(progress) = &mut menu.progress {
                    progress.tick();
                }
            }
            State::InstallJava => {
                let has_finished = if let Some(progress) = &mut self.java_recv {
                    progress.tick();
                    progress.progress.has_finished
                } else {
                    true
                };
                if has_finished {
                    self.java_recv = None;
                    return self.go_to_main_menu(Some(InfoMessage::success("Installed Java")));
                }
            }
            State::ModsDownload(menu) => {
                // Refreshing the mod index used to spawn a full
                // `ModIndex::load` (disk reads + version parse + dir
                // scans) on *every* tick for as long as this screen
                // was open. Throttle to every 15 ticks (~5s at the
                // default idle fps) so freshly installed mods still
                // show up promptly, and skip while downloads are in
                // flight — their index writes could otherwise race
                // this read and surface a spurious error screen.
                if !menu.mods_download_in_progress.is_empty() {
                    return Task::none();
                }
                if self.tick_timer.is_multiple_of(15)
                    && let Some(instance) = self.selected_instance.clone()
                {
                    return MenuModsDownload::tick(instance);
                }
            }
            State::LauncherSettings(_) => {
                // Previously this cloned the whole config and rewrote
                // `config.json` on every tick while Settings was open.
                // Save only when the serialized config actually
                // changed (covers settings mutations that don't
                // clear the autosave flag).
                self.launcher_config_save_if_changed();
            }
            State::EditJarMods(menu) => {
                if self.autosave.insert(AutoSaveKind::Jarmods) {
                    let Some(selected_instance) = self.selected_instance.clone() else {
                        return Task::none();
                    };
                    let mut jarmods = menu.jarmods.clone();
                    return Task::perform(
                        async move { (jarmods.save(&selected_instance).await.strerr(), jarmods) },
                        |n| ManageJarModsMessage::AutosaveFinished(n).into(),
                    );
                }
            }
            State::InstallOptifine(menu) => match menu {
                MenuInstallOptifine::Choosing { .. }
                | MenuInstallOptifine::InstallingB173 { .. } => {}
                MenuInstallOptifine::Installing {
                    optifine_install_progress,
                    java_install_progress,
                    is_java_being_installed,
                    ..
                } => {
                    optifine_install_progress.tick();
                    if let Some(java_progress) = java_install_progress
                        && java_progress.tick()
                    {
                        *is_java_being_installed = true;
                    }
                }
            },
            State::ManagePresets(menu) => {
                if let Some(progress) = &mut menu.progress {
                    progress.tick();
                }
            }
            State::RecommendedMods(menu) => {
                if let MenuRecommendedMods::Loading { progress, .. } = menu {
                    progress.tick();
                }
            }
            State::AccountLoginProgress(progress)
            | State::ImportModpack(progress)
            | State::ExportInstance(MenuExportInstance {
                progress: Some(progress),
                ..
            }) => {
                progress.tick();
            }

            // These menus don't require background ticking
            State::Error { .. }
            | State::LoginAlternate(_)
            | State::AccountLogin
            | State::ExportInstance(_)
            | State::ConfirmAction { .. }
            | State::ChangeLog
            | State::Welcome(_)
            | State::License(_)
            | State::LoginMS(MenuLoginMS { .. })
            | State::GenericMessage(_)
            | State::CurseforgeManualDownload(_)
            | State::LogUploadResult { .. }
            | State::InstallPaper(_)
            | State::CreateShortcut(_)
            | State::ModDescription(_)
            | State::DuplicateInstance(_)
            | State::ExportModsText(_) => {}
        }

        if let Some(started) = self.splash_started
            && started.elapsed() >= std::time::Duration::from_millis(1750)
        {
            self.splash_started = None;
        }

        Task::none()
    }

    pub fn tick_interval(&self) -> u64 {
        if self.splash_started.is_some() {
            // Silky-smooth splash screen animation
            return 30;
        }
        if let State::Launch(menu) = &self.state
            && let Some(LaunchModal::SDragging { .. }) = &menu.modal
        {
            // Faster tick rate for smoother auto-scrolling
            // while dragging in the sidebar
            return 15;
        }

        #[cfg(feature = "auto_update")]
        let update_animating = matches!(
            self.update_state,
            crate::state::LauncherUpdateState::Downloading { .. }
                | crate::state::LauncherUpdateState::ReadyToInstall(_)
                | crate::state::LauncherUpdateState::Checking
        );
        #[cfg(not(feature = "auto_update"))]
        let update_animating = false;

        let mod_store_downloading = matches!(
            &self.state,
            State::ModsDownload(menu) if !menu.mods_download_in_progress.is_empty()
        );
        let install_screen = matches!(
            &self.state,
            State::InstallForge(_)
                | State::InstallJava
                | State::ImportModpack(_)
                | State::InstallFabric(MenuInstallFabric::Loaded {
                    progress: Some(_),
                    ..
                })
                | State::InstallOptifine(
                    MenuInstallOptifine::Installing { .. }
                        | MenuInstallOptifine::InstallingB173 { .. }
                )
                | State::InstallPaper(crate::state::MenuInstallPaper::Installing { .. })
                | State::Create(
                    MenuCreateInstance::DownloadingInstance(_, _)
                        | MenuCreateInstance::ImportingInstance(_)
                )
                | State::DuplicateInstance(crate::state::MenuDuplicateInstance {
                    is_copying: true,
                    ..
                })
        );

        let instance_running = self
            .selected_instance
            .as_ref()
            .is_some_and(|sel| self.instances.is_running(sel));

        if self.is_launching_game
            || update_animating
            || mod_store_downloading
            || install_screen
            || instance_running
        {
            return self.config.c_idle_fps().max(15);
        }

        if matches!(self.state, State::Launch(_)) {
            return self.config.c_idle_fps().max(8);
        }

        self.config.c_idle_fps()
    }

    /// Automatically scrolls the sidebar when dragging near the edges
    fn tick_sidebar_auto_scroll(&self, menu: &MenuLaunch, tasks: &mut Vec<Task<Message>>) {
        const EDGE_THRESHOLD: f32 = 36.0;
        const MIN_SPEED: f32 = 2.0;
        const MAX_SPEED: f32 = 14.0;
        const FALLBACK_TOP: f32 = 60.0;
        const FALLBACK_BOTTOM: f32 = 80.0;

        let Some(LaunchModal::SDragging { .. }) = menu.modal.as_ref() else {
            return;
        };

        let scroll = menu.sidebar_scroll;
        if scroll.remaining <= 0.0 {
            return;
        }

        let bounds = scroll.bounds.unwrap_or_else(|| {
            let (width, height) = self.window_state.size;
            let sidebar_width = width * SIDEBAR_WIDTH;
            let usable_height = (height - FALLBACK_TOP - FALLBACK_BOTTOM).max(0.0);
            Rectangle {
                x: 0.0,
                y: FALLBACK_TOP,
                width: sidebar_width,
                height: usable_height,
            }
        });

        let (mouse_x, mouse_y) = self.window_state.mouse_pos;
        if mouse_x < bounds.x || mouse_x > bounds.x + bounds.width {
            return;
        }

        let top_dist = mouse_y - bounds.y;
        let bottom_dist = bounds.y + bounds.height - mouse_y;
        let mut delta = 0.0;

        if (0.0..EDGE_THRESHOLD).contains(&top_dist) {
            let strength = 1.0 - (top_dist / EDGE_THRESHOLD);
            let speed = MIN_SPEED + (MAX_SPEED - MIN_SPEED) * strength * strength;
            delta = -speed;
        } else if (0.0..EDGE_THRESHOLD).contains(&bottom_dist) {
            let strength = 1.0 - (bottom_dist / EDGE_THRESHOLD);
            let speed = MIN_SPEED + (MAX_SPEED - MIN_SPEED) * strength * strength;
            delta = speed;
        }

        if delta.abs() < f32::EPSILON {
            return;
        }

        let new_offset = (scroll.offset + delta).clamp(0.0, scroll.remaining);

        if (new_offset - scroll.offset).abs() < 0.25 {
            return;
        }

        tasks.push(iced::widget::scrollable::scroll_to(
            iced::widget::scrollable::Id::new("MenuLaunch:sidebar"),
            iced::widget::scrollable::AbsoluteOffset {
                x: 0.0,
                y: new_offset,
            },
        ));
    }

    fn autosave_launcher_config(&mut self) {
        if self.autosave.insert(AutoSaveKind::LauncherConfig) {
            self.launcher_config_save_if_changed();
        }
    }

    /// Writes `config.json` only if it differs from the last
    /// saved/loaded serialization. Callers gate this on the dirty
    /// flag, except the Settings screen which calls it every tick
    /// (serializing a small struct is far cheaper than the previous
    /// clone + disk write + spawn on every tick).
    fn launcher_config_save_if_changed(&mut self) {
        match serde_json::to_string(&self.config) {
            Ok(serialized) if self.launcher_config_snapshot.as_ref() == Some(&serialized) => {
                return;
            }
            Ok(serialized) => {
                self.launcher_config_snapshot = Some(serialized);
            }
            // Practically unreachable for this struct; fall back to
            // the old unconditional save rather than never saving.
            Err(err) => {
                err!("Could not serialize launcher config: {err}");
            }
        }
        let launcher_config = self.config.clone();
        tokio::spawn(async move { launcher_config.save().await });
    }

    fn autosave_instance_config(
        &mut self,
        config: InstanceConfigJson,
        tasks: &mut Vec<Task<Message>>,
    ) {
        let Some(instance) = self.selected_instance.clone() else {
            return;
        };
        let mut config = config;
        if config.enable_logger.is_none() {
            config.enable_logger = Some(true);
        }
        // Serialize once here: the snapshot comparison below needs
        // the exact bytes that would be written to disk.
        let config_json = match serde_json::to_string(&config).json_to() {
            Ok(n) => n,
            Err(err) => {
                err!("Could not serialize instance config: {err}");
                return;
            }
        };
        if self
            .instance_config_snapshot
            .as_ref()
            .is_some_and(|(saved_instance, saved_json)| {
                *saved_instance == instance && *saved_json == config_json
            })
        {
            return;
        }
        self.instance_config_snapshot = Some((instance.clone(), config_json.clone()));
        let cmd = Task::perform(Launcher::save_config(instance, config_json), |n| {
            EditInstanceMessage::ConfigSaved(n.strerr()).into()
        });
        tasks.push(cmd);
    }

    async fn save_config(instance: Instance, config_json: String) -> Result<(), JsonFileError> {
        let config_path = instance.get_instance_path().join("config.json");

        tokio::fs::write(&config_path, config_json)
            .await
            .path(config_path)?;
        Ok(())
    }
}

impl MenuModsDownload {
    fn tick(selected_instance: Instance) -> Task<Message> {
        Task::perform(
            async move { ModIndex::load(&selected_instance).await },
            |n| InstallModsMessage::IndexUpdated(n.strerr()).into(),
        )
    }
}

impl MenuEditMods {
    fn tick(&mut self, instance: &Instance, tick_timer: usize) -> Task<Message> {
        // `sort_mods` clones every downloaded mod's config and
        // re-sorts the whole list; doing that every tick is pure
        // waste because `update.rs` already re-sorts after every
        // list-editing message (including the watcher result
        // messages below). Keep it only as a safety net: populate
        // the initially-empty list, plus a slow periodic re-sync.
        let needs_initial_sort = self.sorted_mods_list.is_empty()
            && (!self.file_data.mod_index.mods.is_empty()
                || !self.locally_installed_mods.is_empty());
        if needs_initial_sort || tick_timer.is_multiple_of(15) {
            self.sort_mods();
        }

        if let Some(progress) = &mut self.updates.progress {
            progress.tick();
            if progress.progress.has_finished {
                self.updates.progress = None;
            }
        }

        // Watcher-driven reloads (dir scans + index parse) are
        // throttled to every 10th tick (~3s at the default idle
        // fps). `peek_changed` doesn't drain the watcher channels,
        // so changes arriving while throttled are picked up at the
        // next gate instead of being lost or spawning overlapping
        // scans on consecutive ticks during file activity bursts.
        let content = &self.file_data.content_watcher;
        let content_pending = [
            &content.mods,
            &content.resource_packs,
            &content.texture_packs,
            &content.shaders,
            &content.data_packs,
        ]
        .iter()
        .any(|w| w.as_ref().is_some_and(FsWatcher::peek_changed));

        let t1 = if content_pending && tick_timer.is_multiple_of(10) {
            match self.file_data.content_watcher.tick() {
                Some(project_type) => MenuEditMods::update_locally_installed_mods(
                    &self.file_data.mod_index,
                    instance,
                    project_type,
                ),
                None => Task::none(),
            }
        } else {
            Task::none()
        };

        let t2 = if self.file_data.index_watcher.peek_changed()
            && tick_timer.is_multiple_of(10)
            && self.file_data.index_watcher.has_changed()
        {
            let i = instance.clone();
            Task::perform(async move { ModIndex::load(&i).await.strerr() }, |n| {
                ManageModsMessage::IndexLoaded(n).into()
            })
        } else {
            Task::none()
        };

        Task::batch([t1, t2])
    }
}

impl MenuCreateInstance {
    fn tick(&mut self) {
        match self {
            MenuCreateInstance::Choosing { .. } => {}
            MenuCreateInstance::DownloadingInstance(progress, _) => {
                progress.tick();
            }
            MenuCreateInstance::ImportingInstance(progress) => {
                progress.tick();
            }
        }
    }
}
