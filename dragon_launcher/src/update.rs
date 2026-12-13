use iced::Task;
use ql_core::{InstanceKind, IntoIoError, IntoStringError, err, file_utils::DirItem, info};
use std::fmt::Write;

#[allow(unused)]
use owo_colors::OwoColorize;

#[cfg(feature = "auto_update")]
use crate::launcher_update::UpdateCheckInfo;
use crate::state::{
    AutoSaveKind, CustomJarState, InfoMessage, Launcher, ManageModsMessage, MenuExportInstance,
    MenuLicense, MenuWelcome, Message, ProgressBar, State,
};

impl Launcher {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        self.window_state.mouse_pos = crate::current_mouse_pos();
        match message {
            Message::Nothing | Message::CoreCleanComplete(Ok(())) | Message::Done(Ok(())) => {}
            Message::Error(err) | Message::Done(Err(err)) => self.set_error(err),
            Message::Multiple(msgs) => {
                let mut task = Task::none();
                for msg in msgs {
                    task = task.chain(self.update(msg));
                }
                return task;
            }

            Message::CoreTryQuit => {
                let safe_to_exit = self.instances.safe_to_quit()
                    && (self.key_escape_back(false).0 || matches!(self.state, State::Launch(_)));

                if safe_to_exit {
                    info!(no_log, "CTRL-Q pressed, closing launcher...");
                    return self.close_launcher();
                }
            }

            Message::CoreCleanComplete(Err(err)) => {
                err!(no_log, "{err}");
            }

            Message::CoreAutoCleanupDone(bytes) => {
                self.config.cleanup_set_now();
                let config = self.config.clone();
                tokio::spawn(async move { config.save().await });

                if bytes > 0 {
                    let size = crate::message_update::format_memory_bytes(bytes);
                    info!(no_log, "Auto-cleaned {size}");

                    let msg_text = if self.config.c_language() == "ar" {
                        format!("حرّر التنظيف الأسبوعي {size} من مساحة القرص")
                    } else {
                        format!("Weekly cleanup freed {size} of disk space")
                    };
                    let message = InfoMessage::success(msg_text);
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(message);
                    } else {
                        self.pending_info_message = Some(message);
                    }
                }
            }

            Message::UninstallLoaderEnd(Err(err))
            | Message::InstallForgeEnd(Err(err))
            | Message::CoreListLoaded(Err(err)) => self.set_error(err),

            Message::WelcomeContinueToTheme => {
                self.state = State::Welcome(MenuWelcome::P2Theme);
            }
            Message::WelcomeContinueToAuth => {
                self.state = State::Welcome(MenuWelcome::P3Auth);
            }

            Message::Launch(msg) => return self.update_launch(msg),
            Message::MainMenu(msg) => return self.update_main_menu(msg),
            Message::Sidebar(msg) => return self.update_sidebar(msg),
            Message::DuplicateInstance(msg) => return self.update_duplicate_instance(msg),
            Message::Account(msg) => return self.update_account(msg),
            Message::ExportMods(msg) => return self.update_export_mods(msg),
            Message::ManageJarMods(msg) => return self.update_manage_jar_mods(msg),
            Message::RecommendedMods(msg) => return self.update_recommended_mods(msg),
            Message::Window(msg) => return self.update_window_msg(msg),
            Message::Notes(msg) => return self.update_notes(msg),
            Message::GameLog(msg) => return self.update_game_log(msg),
            Message::LauncherSettings(msg) => return self.update_launcher_settings(msg),
            Message::InstallOptifine(msg) => return self.update_install_optifine(msg),
            Message::InstallPaper(msg) => return self.update_install_paper(msg),
            Message::ModDescription(msg) => return self.update_mod_description(msg),
            Message::ModsLibrary(msg) => return self.update_mods_library(msg),
            Message::CreateInstance(msg) => return self.update_create_instance(msg),
            Message::Shortcut(msg) => match self.update_shortcut(msg) {
                Ok(n) => return n,
                Err(e) => self.set_error(e),
            },

            Message::ManageMods(msg) => {
                let sort = msg.edits_mod_list();
                let t = self.update_manage_mods(msg);
                if sort && let State::EditMods(menu) = &mut self.state {
                    menu.sort_mods();
                }
                return t;
            }

            Message::DeleteInstanceMenu => self.go_to_delete_instance_menu(),
            Message::DeleteInstance => return self.delete_instance_confirm(),

            Message::MScreenOpen {
                message,
                clear_selection,
            } => {
                self.images.clear_full_images();
                if clear_selection {
                    self.unselect_instance();
                }
                return self.go_to_main_menu(message);
            }
            Message::EditInstance(message) => {
                if message.edits_config() {
                    self.autosave.remove(&AutoSaveKind::InstanceConfig);
                }
                match self.update_edit_instance(message) {
                    Ok(n) => return n,
                    Err(err) => self.set_error(err),
                }
            }
            Message::InstallFabric(message) => return self.update_install_fabric(message),
            Message::CoreOpenLink(dir) => _ = open::that_detached(&dir),
            Message::CoreOpenPath(dir) => {
                if !dir.exists()
                    && dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        matches!(
                            n,
                            "jarmods"
                                | "screenshots"
                                | "saves"
                                | "mods"
                                | "shaderpacks"
                                | "resourcepacks"
                                | "datapacks"
                                | "backups"
                                | "logs"
                        )
                    })
                {
                    _ = std::fs::create_dir_all(&dir);
                }
                _ = open::that_detached(&dir);
            }
            Message::FilesNavigate(path) => {
                if let Some(selected) = &self.selected_instance {
                    crate::menu_renderer::files_navigate(selected.get_instance_path(), path);
                }
            }
            Message::WorldBackup(world_path) => {
                if let Some(instance) = self.selected_instance.clone() {
                    let msg = if self.config.c_language() == "ar" {
                        "جارٍ إنشاء نسخة احتياطية للعالم..."
                    } else {
                        "Backing up world..."
                    };
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(InfoMessage::success(msg));
                    }
                    return Task::perform(
                        async move {
                            let backups_dir = instance.get_dot_minecraft_path().join("backups");
                            tokio::fs::create_dir_all(&backups_dir)
                                .await
                                .map_err(|e| e.to_string())?;
                            let name = world_path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| "world".to_owned());
                            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                            let backup_name = format!("{name}-{stamp}");
                            let dest = backups_dir.join(&backup_name);
                            ql_core::file_utils::copy_dir_recursive(&world_path, &dest)
                                .await
                                .map_err(|e| e.to_string())?;
                            Ok(backup_name)
                        },
                        Message::WorldBackupDone,
                    );
                }
            }
            Message::WorldBackupDone(res) => match res {
                Ok(backup_name) => {
                    let msg = if self.config.c_language() == "ar" {
                        format!("تم حفظ النسخة الاحتياطية للعالم: {backup_name}")
                    } else {
                        format!("World backup saved: {backup_name}")
                    };
                    let info_msg = InfoMessage::success(msg);
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(info_msg);
                    } else {
                        self.pending_info_message = Some(info_msg);
                    }
                }
                Err(err) => self.set_error(err),
            },
            Message::DeleteScreenshot(path) => {
                if std::fs::remove_file(&path).is_ok() {
                    if let Some(parent) = path.parent() {
                        crate::menu_renderer::invalidate_screenshots_cache(parent);
                    }
                    let msg = if self.config.c_language() == "ar" {
                        "تم حذف اللقطة"
                    } else {
                        "Screenshot deleted"
                    };
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(InfoMessage::success(msg));
                    }
                }
            }
            Message::CoreCopyError => {
                if let State::Error { error } = &self.state {
                    return iced::clipboard::write(format!("(DragonLauncher): {error}"));
                }
            }
            Message::CoreCopyLog => {
                let text = ql_core::print::get();

                let mut log = String::new();
                for (line, kind) in text {
                    _ = writeln!(log, "{kind} {line}");
                }
                return iced::clipboard::write(format!("DragonLauncher Log:\n{log}"));
            }
            Message::CoreImageDownloaded(res) => {
                match res {
                    Ok(image) => {
                        self.images.insert_image(image);
                    }
                    Err(err) => {
                        err!(no_log, "Could not download image: {err}");
                    }
                }
                let next = self.images.task_get_imgs_to_load();
                if !next.is_empty() {
                    return Task::batch(next);
                }
            }
            Message::CoreTick => {
                self.tick_timer = self.tick_timer.wrapping_add(1);
                let mut tasks = self.images.task_get_imgs_to_load();
                tasks.push(self.tick());

                // HOOK: Decorations
                // tasks.push(
                //     iced::window::get_latest()
                //         .and_then(iced::window::get_maximized)
                //         .map(|m| WindowMessage::IsMaximized(m).into()),
                // );

                let custom_jars_changed = self
                    .custom_jar
                    .as_ref()
                    .is_some_and(|n| n.watcher.has_changed());

                if custom_jars_changed {
                    tasks.push(CustomJarState::load());
                }

                self.instances
                    .tick(&mut tasks, &mut self.state, self.selected_instance.as_ref());

                return Task::batch(tasks);
            }
            Message::UninstallLoaderStart => {
                let Some(instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                return Task::perform(
                    ql_mod_manager::loaders::uninstall_loader(instance),
                    Message::UninstallLoaderEnd,
                );
            }
            Message::InstallForge(kind) => {
                return self.install_forge(kind);
            }
            Message::InstallForgeEnd(Ok(())) => {
                return self
                    .go_to_edit_mods_menu(Some(InfoMessage::success("Installed Forge/NeoForge")));
            }
            Message::UninstallLoaderEnd(Ok(())) => {
                return self.go_to_edit_mods_menu(Some(InfoMessage::success("Uninstalled loader")));
            }

            Message::UpdateCheckManual => {
                #[cfg(feature = "auto_update")]
                {
                    if matches!(
                        self.update_state,
                        crate::state::LauncherUpdateState::Checking
                            | crate::state::LauncherUpdateState::Downloading { .. }
                    ) {
                        return Task::none();
                    }
                    self.manual_update_check = true;
                    self.update_state = crate::state::LauncherUpdateState::Checking;
                    let checking_msg = if self.config.c_language() == "ar" {
                        "جارٍ البحث عن تحديثات DragonLauncher على GitHub..."
                    } else {
                        "Checking GitHub for DragonLauncher updates..."
                    };
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(InfoMessage::success(checking_msg));
                    } else {
                        self.pending_info_message = Some(InfoMessage::success(checking_msg));
                    }
                    return Task::perform(
                        async move { crate::launcher_update::check().await.strerr() },
                        Message::UpdateCheckResult,
                    );
                }
            }
            #[cfg(feature = "auto_update")]
            Message::UpdateCheckResult(res) => {
                let was_manual = std::mem::take(&mut self.manual_update_check);
                match res {
                    Ok(UpdateCheckInfo::UpToDate) => {
                        self.update_state = crate::state::LauncherUpdateState::Idle;
                        self.config.update_set_now();
                        self.autosave.remove(&AutoSaveKind::LauncherConfig);
                        ql_core::pt!(no_log, "{}", "Latest version".bright_black());
                        if was_manual {
                            let msg = if self.config.c_language() == "ar" {
                                "أنت تستخدم أحدث إصدار من DragonLauncher!"
                            } else {
                                "DragonLauncher is already up to date!"
                            };
                            let info_msg = InfoMessage::success(msg);
                            if let State::Launch(menu) = &mut self.state {
                                menu.message = Some(info_msg);
                            } else {
                                self.pending_info_message = Some(info_msg);
                            }
                        }
                    }
                    Ok(UpdateCheckInfo::NewVersion { available, .. }) => {
                        let tag = available.tag.clone();
                        let asset_size = available.asset_size;
                        let release_url = available.release_url.clone();
                        self.update_state = crate::state::LauncherUpdateState::Downloading {
                            tag,
                            asset_size,
                            release_url,
                        };
                        return Task::perform(
                            async move {
                                crate::launcher_update::download_to_staging(available)
                                    .await
                                    .strerr()
                            },
                            Message::UpdateDownloaded,
                        );
                    }
                    Err(err) => {
                        self.update_state = crate::state::LauncherUpdateState::Idle;
                        ql_core::pt!(no_log, "{}", err.bright_black());
                        if was_manual {
                            let msg = if self.config.c_language() == "ar" {
                                format!("تعذّر التحقق من التحديثات: {err}")
                            } else {
                                format!("Could not check for updates: {err}")
                            };
                            let info_msg = InfoMessage::error(msg);
                            if let State::Launch(menu) = &mut self.state {
                                menu.message = Some(info_msg);
                            } else {
                                self.pending_info_message = Some(info_msg);
                            }
                        }
                    }
                }
            }
            #[cfg(feature = "auto_update")]
            Message::UpdateDownloaded(res) => match res {
                Ok(staged) => {
                    self.update_state = crate::state::LauncherUpdateState::ReadyToInstall(staged);
                }
                Err(err) => {
                    let (tag, release_url) = match &self.update_state {
                        crate::state::LauncherUpdateState::Downloading {
                            tag, release_url, ..
                        } => (tag.clone(), release_url.clone()),
                        _ => (
                            "latest".to_owned(),
                            "https://github.com/Ahmaddragon11/DragonLauncher/releases".to_owned(),
                        ),
                    };
                    ql_core::err!("Background launcher update download failed: {err}");
                    self.update_state = crate::state::LauncherUpdateState::Failed {
                        tag,
                        error: err,
                        release_url,
                    };
                }
            },
            #[cfg(feature = "auto_update")]
            Message::UpdateRestartNow => {
                let staged = match std::mem::take(&mut self.update_state) {
                    crate::state::LauncherUpdateState::ReadyToInstall(s)
                    | crate::state::LauncherUpdateState::InstallOnExit(s) => Some(s),
                    other => {
                        self.update_state = other;
                        None
                    }
                };
                if let Some(staged) = staged {
                    if let Err(err) = crate::launcher_update::apply_staged_update(&staged, true) {
                        self.set_error(format!("Failed to launch update installer: {err}"));
                    } else {
                        return self.close_launcher();
                    }
                }
            }
            #[cfg(feature = "auto_update")]
            Message::UpdateInstallOnExit => {
                if let crate::state::LauncherUpdateState::ReadyToInstall(staged) =
                    std::mem::take(&mut self.update_state)
                {
                    let msg = if self.config.c_language() == "ar" {
                        format!(
                            "تم حفظ التحديث ({}) — سيُثبّت تلقائيًا عند إغلاق اللانشر.",
                            staged.tag
                        )
                    } else {
                        format!(
                            "Update ({}) queued — it will install automatically when you close DragonLauncher.",
                            staged.tag
                        )
                    };
                    self.update_state = crate::state::LauncherUpdateState::InstallOnExit(staged);
                    let info_msg = InfoMessage::success(msg);
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(info_msg);
                    } else {
                        self.pending_info_message = Some(info_msg);
                    }
                }
            }
            #[cfg(feature = "auto_update")]
            Message::UpdateDismiss => {
                self.update_state = crate::state::LauncherUpdateState::Idle;
            }
            #[cfg(feature = "auto_update")]
            Message::UpdateRetry => {
                self.update_state = crate::state::LauncherUpdateState::Idle;
                return self.update(Message::UpdateCheckManual);
            }
            #[cfg(feature = "auto_update")]
            Message::UpdateDownloadStart => return self.update_download_start(),
            #[cfg(feature = "auto_update")]
            Message::UpdateDownloadEnd(result) => {
                if let Err(err) = result {
                    self.set_error(format!("Update installation failed! Please obtain DragonLauncher builds from the official DragonLauncher releases page.\n\n{err}"));
                } else {
                    return self.close_launcher();
                }
            }

            Message::ServerCommandEdit(command) => {
                if let Some(server) = self.selected_instance.as_ref()
                    && server.is_server()
                {
                    self.instances.server_cmd_edit(server, command);
                }
            }
            Message::ServerCommandSubmit => {
                if let Some(server) = self.selected_instance.as_ref()
                    && server.is_server()
                {
                    self.instances.server_cmd_submit(server);
                }
            }
            Message::CoreListLoaded(Ok((list, kind))) => {
                self.core_list_loaded(list, kind);
            }
            Message::CoreCopyText(txt) => {
                return iced::clipboard::write(txt);
            }
            Message::InstallMods(msg) => return self.update_install_mods(msg),
            Message::CoreOpenChangeLog => {
                self.state = State::ChangeLog;
            }
            Message::CoreOpenIntro => {
                self.state = State::Welcome(MenuWelcome::P1InitialScreen);
            }
            Message::EditPresets(msg) => return self.update_edit_presets(msg),
            Message::UninstallLoaderConfirm(msg, name) => {
                let is_ar = self.config.c_language() == "ar";
                self.state = State::ConfirmAction {
                    msg1: if is_ar {
                        format!("إلغاء تثبيت {name}")
                    } else {
                        format!("uninstall {name}")
                    },
                    msg2: if is_ar {
                        "يمكنك إعادة تثبيته لاحقًا في أي وقت".to_owned()
                    } else {
                        "This should be fine, you can always reinstall it later".to_owned()
                    },
                    yes: *msg,
                    no: ManageModsMessage::Open.into(),
                }
            }
            Message::ShowScreen(msg) => {
                self.state = State::GenericMessage(msg);
            }
            Message::CoreEvent(event, status) => return self.iced_event(event, status),
            Message::CoreLogToggle => {
                self.is_log_open = !self.is_log_open;
            }
            Message::CoreLogScroll(lines) => {
                let new_scroll = self.log_scroll - lines;
                if new_scroll >= 0 {
                    self.log_scroll = new_scroll;
                }
            }
            Message::CoreLogScrollAbsolute(lines) => {
                self.log_scroll = lines;
            }

            Message::ExportInstanceOpen => {
                let Some(instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                self.state = State::ExportInstance(MenuExportInstance {
                    ui_lang: self.config.c_language().to_owned(),
                    entries: None,
                    progress: None,
                });
                return Task::perform(
                    ql_core::file_utils::read_filenames_from_dir(
                        instance.get_dot_minecraft_path(),
                    ),
                    |n| Message::ExportInstanceLoaded(n.strerr()),
                );
            }
            Message::ExportInstanceLoaded(res) => {
                let mut entries: Vec<(DirItem, bool)> = match res {
                    Ok(n) => n
                        .into_iter()
                        .map(|n| {
                            let enabled = !(n.name == ".fabric"
                                || n.name == "logs"
                                || n.name == "command_history.txt"
                                || n.name == "realms_persistence.json"
                                || n.name == "debug"
                                || n.name == ".cache"
                                // Common mods...
                                || n.name == "authlib-injector.log"
                                || n.name == "easy_npc"
                                || n.name == "CustomSkinLoader"
                                || n.name == ".bobby");
                            (n, enabled)
                        })
                        .filter(|(n, _)| {
                            !(n.name == "mod_index.json"
                                || n.name == "launcher_profiles.json"
                                || n.name == "launcher_profiles_microsoft_store.json")
                        })
                        .collect(),
                    Err(err) => {
                        self.set_error(err);
                        return Task::none();
                    }
                };
                entries.sort_by(|(a, _), (b, _)| {
                    // Folders before files, and then sorted alphabetically
                    a.is_file.cmp(&b.is_file).then_with(|| a.name.cmp(&b.name))
                });
                if let State::ExportInstance(menu) = &mut self.state {
                    menu.entries = Some(entries);
                }
            }
            Message::ExportInstanceToggleItem(idx, t) => {
                if let State::ExportInstance(MenuExportInstance {
                    entries: Some(entries),
                    ..
                }) = &mut self.state
                    && let Some((_, b)) = entries.get_mut(idx)
                {
                    *b = t;
                }
            }
            Message::ExportInstanceStart => {
                let Some(instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                if let State::ExportInstance(MenuExportInstance {
                    entries: Some(entries),
                    progress,
                    ..
                }) = &mut self.state
                {
                    let (send, recv) = std::sync::mpsc::channel();
                    *progress = Some(ProgressBar::with_recv(recv));

                    let exceptions = entries
                        .iter()
                        .filter_map(|(n, b)| (!b).then_some(format!(".minecraft/{}", n.name)))
                        .collect();

                    return Task::perform(
                        ql_packager::export_instance(instance, exceptions, Some(send)),
                        |n| Message::ExportInstanceFinished(n.strerr()),
                    );
                }
            }
            Message::ExportInstanceFinished(res) => match res {
                Ok(bytes) => {
                    if let Some(path) = rfd::FileDialog::new().save_file() {
                        if let Err(err) = std::fs::write(&path, bytes).path(path) {
                            self.set_error(err);
                        } else {
                            return self.go_to_main_menu(None);
                        }
                    } else if let State::ExportInstance(menu) = &mut self.state {
                        menu.progress = None;
                    }
                }
                Err(err) => self.set_error(err),
            },
            Message::LicenseOpen => {
                self.go_to_licenses_menu();
            }
            Message::LicenseChangeTab(tab) => {
                self.go_to_licenses_menu();
                if let State::License(menu) = &mut self.state {
                    menu.selected_tab = tab;
                    menu.content = iced::widget::text_editor::Content::with_text(tab.get_text());
                }
            }
            Message::LicenseAction(action) => {
                match action {
                    // Stop anyone from editing the license text
                    iced::widget::text_editor::Action::Edit(_) => {}
                    // Allow all other actions (movement, selection, clicking, scrolling, etc.)
                    _ => {
                        if let State::License(menu) = &mut self.state {
                            menu.content.perform(action);
                        }
                    }
                }
            }
            Message::CoreFocusNext => {
                return iced::widget::focus_next();
            }
            Message::CoreHideModal => {
                self.hide_submenu();
                if let State::EditMods(menu) = &mut self.state {
                    return menu.scroll_fix();
                }
            }
            Message::SplashDismiss => {
                self.splash_started = None;
            }
        }
        Task::none()
    }

    fn core_list_loaded(&mut self, list: Vec<String>, kind: InstanceKind) {
        if let Some((ref name, p_kind, target_folder, ref after_src)) =
            self.pending_instance_placement
            && p_kind == kind
            && list.iter().any(|n| n == name)
        {
            let name_arc: std::sync::Arc<str> = std::sync::Arc::from(name.as_str());
            let after_clone = after_src.clone();
            self.config.c_sidebar().insert_instance_at(
                name_arc,
                kind,
                target_folder,
                after_clone.as_ref(),
            );
            self.pending_instance_placement = None;
        }
        self.config.update_sidebar(&list, kind);
        self.autosave.remove(&AutoSaveKind::LauncherConfig);

        let persistent = self.config.c_persistent();

        let p_kind = persistent
            .selected_instance_kind
            .unwrap_or(InstanceKind::Client);
        let selected_instance_disappeared = p_kind == kind
            && persistent
                .selected_instance
                .as_ref()
                .is_some_and(|p| !list.iter().any(|n| n == &**p));
        if selected_instance_disappeared {
            self.unselect_instance();
        }

        self.instances.list_loaded(list, kind);
    }

    fn go_to_licenses_menu(&mut self) {
        if let State::License(_) = self.state {
            return;
        }
        let selected_tab = crate::state::LicenseTab::Gpl3;
        self.state = State::License(MenuLicense {
            selected_tab,
            content: iced::widget::text_editor::Content::with_text(selected_tab.get_text()),
        });
    }
}
