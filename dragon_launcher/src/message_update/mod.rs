use std::path::Path;

use frostmark::MarkState;
use iced::{Task, futures::executor::block_on, widget::text_editor};
use ql_core::{IntoStringError, Loader, OptifineUniqueVersion};
use ql_mod_manager::{loaders, store};

mod accounts;
mod create_instance;
mod discord_rpc;
mod edit_instance;
mod main_menu;
mod manage_mods;
mod mod_store;
mod presets;
mod recommended;
mod settings;
mod shortcuts;

use crate::state::{
    self, GameLogMessage, InfoMessage, InstallFabricMessage, InstallOptifineMessage,
    InstallPaperMessage, InstanceNotes, Launcher, LauncherSettingsTab, MenuInstallFabric,
    MenuInstallOptifine, MenuInstallPaper, MenuModDescription, Message, ModDescriptionMessage,
    NotesMessage, ProgressBar, State, WindowMessage,
};

pub use discord_rpc::PresenceConnectionState;

pub const MSG_RESIZE: &str = "Resize your window to apply the changes.";

impl Launcher {
    pub fn update_install_fabric(&mut self, message: InstallFabricMessage) -> Task<Message> {
        match message {
            InstallFabricMessage::End(result) => match result {
                Ok(()) => {
                    return self
                        .go_to_edit_mods_menu(Some(InfoMessage::success("Installed Fabric")));
                }
                Err(err) => self.set_error(err),
            },
            InstallFabricMessage::VersionSelected(selection) => {
                if let State::InstallFabric(MenuInstallFabric::Loaded { fabric_version, .. }) =
                    &mut self.state
                {
                    *fabric_version = selection;
                }
            }
            InstallFabricMessage::VersionsLoaded(result) => match result {
                Ok(list) => {
                    let ui_lang = self.config.c_language().to_owned();
                    if let State::InstallFabric(menu) = &mut self.state {
                        let (regular_list, backend) = list.clone().just_get_one();
                        *menu = if !list.is_unsupported()
                            && let Some(first) = regular_list.first()
                        {
                            MenuInstallFabric::Loaded {
                                ui_lang: ui_lang.clone(),
                                backend,
                                fabric_version: first.loader.version.clone(),
                                fabric_versions: list,
                                progress: None,
                            }
                        } else {
                            MenuInstallFabric::Unsupported {
                                ui_lang,
                                is_quilt: menu.is_quilt(),
                            }
                        };
                    }
                }
                Err(err) => self.set_error(err),
            },
            InstallFabricMessage::ChangeBackend(b) => {
                if let State::InstallFabric(MenuInstallFabric::Loaded {
                    backend,
                    fabric_version,
                    fabric_versions,
                    ..
                }) = &mut self.state
                {
                    *backend = b;
                    if let Some(n) = fabric_versions
                        .clone()
                        .get_specific(b)
                        .and_then(|n| n.first().cloned())
                    {
                        *fabric_version = n.loader.version;
                    }
                }
            }
            InstallFabricMessage::ButtonClicked => {
                if let State::InstallFabric(MenuInstallFabric::Loaded {
                    fabric_version,
                    progress,
                    backend,
                    ..
                }) = &mut self.state
                {
                    if progress.is_some() {
                        // Install already running; don't start a second one
                        // (it would orphan the first progress bar).
                        return Task::none();
                    }
                    let (sender, receiver) = std::sync::mpsc::channel();
                    *progress = Some(ProgressBar::with_recv(receiver));
                    let loader_version = fabric_version.clone();

                    let instance_name = self.selected_instance.clone().unwrap();
                    let backend = *backend;
                    return Task::perform(
                        async move {
                            loaders::fabric::install(
                                Some(loader_version),
                                instance_name,
                                Some(&sender),
                                backend,
                            )
                            .await
                        },
                        |m| InstallFabricMessage::End(m.strerr()).into(),
                    );
                }
            }
            InstallFabricMessage::ScreenOpen { is_quilt } => {
                let instance_name = self.selected_instance.clone().unwrap();
                let (task, handle) = Task::perform(
                    loaders::fabric::get_list_of_versions(instance_name, is_quilt),
                    |m| InstallFabricMessage::VersionsLoaded(m.strerr()).into(),
                )
                .abortable();

                self.state = State::InstallFabric(MenuInstallFabric::Loading {
                    ui_lang: self.config.c_language().to_owned(),
                    is_quilt,
                    _loading_handle: handle.abort_on_drop(),
                });

                return task;
            }
        }
        Task::none()
    }

    pub fn update_install_optifine(&mut self, message: InstallOptifineMessage) -> Task<Message> {
        match message {
            InstallOptifineMessage::ScreenOpen => {
                let is_forge_installed = if let State::EditMods(menu) = &self.state {
                    menu.file_data.config.mod_type == Loader::Forge
                } else {
                    false
                };
                let optifine_unique_version = if is_forge_installed {
                    Some(OptifineUniqueVersion::Forge)
                } else {
                    block_on(OptifineUniqueVersion::get(self.instance()))
                };

                if let Some(version @ OptifineUniqueVersion::B1_7_3) = optifine_unique_version {
                    self.state = State::InstallOptifine(MenuInstallOptifine::InstallingB173 {
                        ui_lang: self.config.c_language().to_owned(),
                    });

                    let selected_instance = self.selected_instance.clone().unwrap();
                    let url = version.get_url().0;
                    return Task::perform(
                        loaders::optifine::install_b173(selected_instance, url),
                        |n| InstallOptifineMessage::End(n.strerr()).into(),
                    );
                }

                self.state = State::InstallOptifine(MenuInstallOptifine::Choosing {
                    ui_lang: self.config.c_language().to_owned(),
                    optifine_unique_version,
                    delete_installer: true,
                    drag_and_drop_hovered: false,
                });
            }
            InstallOptifineMessage::DeleteInstallerToggle(t) => {
                if let State::InstallOptifine(MenuInstallOptifine::Choosing {
                    delete_installer,
                    ..
                }) = &mut self.state
                {
                    *delete_installer = t;
                }
            }
            InstallOptifineMessage::SelectInstallerStart => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("jar/zip", &["jar", "zip"])
                    .set_title("Select OptiFine Installer")
                    .pick_file()
                {
                    return self.install_optifine_confirm(&path);
                }
            }
            InstallOptifineMessage::End(result) => {
                if let Err(err) = result {
                    self.set_error(err);
                } else {
                    return self
                        .go_to_edit_mods_menu(Some(InfoMessage::success("Installed Optifine")));
                }
            }
        }
        Task::none()
    }

    pub fn install_optifine_confirm(&mut self, installer_path: &Path) -> Task<Message> {
        let (p_sender, p_recv) = std::sync::mpsc::channel();
        let (j_sender, j_recv) = std::sync::mpsc::channel();

        let instance = self.instance().clone();
        debug_assert!(!instance.is_server());

        let optifine_unique_version =
            if let State::InstallOptifine(MenuInstallOptifine::Choosing {
                optifine_unique_version,
                ..
            }) = &self.state
            {
                *optifine_unique_version
            } else {
                block_on(OptifineUniqueVersion::get(&instance))
            };

        let delete_installer = if let State::InstallOptifine(MenuInstallOptifine::Choosing {
            delete_installer,
            ..
        }) = &self.state
        {
            *delete_installer
        } else {
            false
        };

        self.state = State::InstallOptifine(MenuInstallOptifine::Installing {
            ui_lang: self.config.c_language().to_owned(),
            optifine_install_progress: ProgressBar::with_recv(p_recv),
            java_install_progress: Some(ProgressBar::with_recv(j_recv)),
            is_java_being_installed: false,
        });

        let installer_path = installer_path.to_owned();
        Task::perform(
            async move {
                // OptiFine does not support servers
                // so it's safe to assume we've selected an instance.
                let res = loaders::optifine::install(
                    instance,
                    installer_path.clone(),
                    Some(p_sender),
                    Some(j_sender),
                    optifine_unique_version,
                )
                .await
                .strerr();

                if res.is_ok()
                    && delete_installer
                    && installer_path.extension().is_some_and(|n| {
                        let n = n.to_ascii_lowercase();
                        n == "jar" || n == "zip"
                    })
                {
                    _ = tokio::fs::remove_file(installer_path).await;
                }
                res
            },
            |n| InstallOptifineMessage::End(n).into(),
        )
    }

    fn should_split_args(&self) -> bool {
        if let State::Launch(launch_menu) = &self.state
            && let Some(menu) = &launch_menu.edit_instance
        {
            menu.arg_split_by_space
        } else if let State::LauncherSettings(menu) = &self.state {
            menu.arg_split_by_space
        } else {
            true
        }
    }

    pub fn go_to_launcher_settings(&mut self, selected_tab: LauncherSettingsTab) {
        self.state = State::LauncherSettings(state::MenuLauncherSettings {
            temp_scale: self.config.ui_scale.unwrap_or(1.0),
            selected_tab,
            arg_split_by_space: true,
            autostart_enabled: crate::self_install::is_autostart_enabled(),
            outmsg: None,
            outmsg_at: state::SettingsOutmsg::Assets,
        });
    }

    pub fn update_install_paper(&mut self, msg: InstallPaperMessage) -> Task<Message> {
        match msg {
            InstallPaperMessage::VersionSelected(v) => {
                if let State::InstallPaper(MenuInstallPaper::Loaded { version, .. }) =
                    &mut self.state
                {
                    *version = v;
                }
            }
            InstallPaperMessage::VersionsLoaded(res) => match res {
                Ok(list) => {
                    let Some(version) = list.first().cloned() else {
                        self.set_error("No compatible Paper versions found");
                        return Task::none();
                    };
                    self.state = State::InstallPaper(MenuInstallPaper::Loaded {
                        ui_lang: self.config.c_language().to_owned(),
                        version,
                        versions: list,
                    });
                }
                Err(err) => self.set_error(err),
            },
            InstallPaperMessage::ScreenOpen => {
                if let State::EditMods(menu) = &self.state {
                    let (task, handle) = Task::perform(
                        loaders::paper::get_list_of_versions(
                            menu.file_data.details.get_id().into_owned(),
                        ),
                        |n| Message::InstallPaper(InstallPaperMessage::VersionsLoaded(n.strerr())),
                    )
                    .abortable();
                    self.state = State::InstallPaper(MenuInstallPaper::Loading {
                        ui_lang: self.config.c_language().to_owned(),
                        _handle: handle.abort_on_drop(),
                    });
                    return task;
                }
            }
            InstallPaperMessage::ButtonClicked => {
                let instance_name = self.instance().get_name().to_owned();
                let version =
                    if let State::InstallPaper(MenuInstallPaper::Loaded { version, .. }) =
                        &self.state
                    {
                        Some(version.clone())
                    } else {
                        // Not on the picker screen (e.g. install already
                        // running); don't start a duplicate install.
                        return Task::none();
                    };
                self.state = State::InstallPaper(MenuInstallPaper::Installing {
                    ui_lang: self.config.c_language().to_owned(),
                });
                return Task::perform(
                    loaders::paper::install(instance_name, version.into()),
                    |n| Message::InstallPaper(InstallPaperMessage::End(n.strerr())),
                );
            }
            InstallPaperMessage::End(res) => {
                if let Err(err) = res {
                    self.set_error(err);
                } else {
                    return self
                        .go_to_edit_mods_menu(Some(InfoMessage::success("Installed Paper")));
                }
            }
        }
        Task::none()
    }

    pub fn update_window_msg(&mut self, msg: WindowMessage) -> Task<Message> {
        match msg {
            WindowMessage::Dragged => iced::window::get_latest().and_then(iced::window::drag),
            // WindowMessage::Resized(dir) => {
            //     return iced::window::get_latest()
            //         .and_then(move |id| iced::window::drag_resize(id, dir));
            // }
            WindowMessage::ClickMinimize => {
                iced::window::get_latest().and_then(|id| iced::window::minimize(id, true))
            }
            WindowMessage::ClickMaximize => iced::window::get_latest().and_then(|id| {
                iced::window::get_maximized(id)
                    .map(Some)
                    .and_then(move |max| iced::window::maximize(id, !max))
            }),
            WindowMessage::ClickClose => self.close_launcher(),
            // WindowMessage::IsMaximized(n) => {
            //     self.window_state.is_maximized = n;
            //     Task::none()
            // }
        }
    }

    pub fn update_notes(&mut self, msg: NotesMessage) -> Task<Message> {
        match msg {
            NotesMessage::Loaded(res) => match res {
                Ok(notes) => {
                    if let State::Launch(menu) = &mut self.state {
                        let mark_state = MarkState::with_html_and_markdown(&notes);
                        menu.notes = Some(InstanceNotes::Viewing {
                            content: notes,
                            mark_state,
                        });
                    }
                }
                Err(err) => {
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(InfoMessage::error(format!(
                            "Couldn't load instance notes: {err}"
                        )));
                    }
                }
            },
            NotesMessage::OpenEdit => {
                if let State::Launch(menu) = &mut self.state {
                    let existing = match &menu.notes {
                        Some(InstanceNotes::Viewing { content, .. }) => content.as_str(),
                        Some(InstanceNotes::Editing { .. }) => return Task::none(),
                        None => "",
                    };
                    menu.notes = Some(InstanceNotes::Editing {
                        text_editor: text_editor::Content::with_text(existing),
                    });
                }
            }
            NotesMessage::Edit(action) => {
                if let State::Launch(launch_menu) = &mut self.state
                    && let Some(InstanceNotes::Editing { text_editor, .. }) = &mut launch_menu.notes
                {
                    text_editor.perform(action);
                }
            }
            NotesMessage::SaveEdit => {
                let Some(instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                if let State::Launch(launch_menu) = &mut self.state
                    && let Some(InstanceNotes::Editing { text_editor, .. }) = &mut launch_menu.notes
                {
                    let content = text_editor.text();

                    launch_menu.notes = Some(InstanceNotes::Viewing {
                        mark_state: MarkState::with_html_and_markdown(&content),
                        content: content.clone(),
                    });

                    let saved_msg = if self.config.c_language() == "ar" {
                        "تم حفظ الملاحظات"
                    } else {
                        "Notes saved"
                    };
                    return Task::perform(
                        ql_instances::notes::write(instance, content),
                        move |r| match r {
                            Ok(()) => crate::state::MainMenuMessage::SetInfoMessage(Some(
                                InfoMessage::success(saved_msg),
                            ))
                            .into(),
                            Err(err) => Message::Error(format!(
                                "Couldn't save instance notes: {err}\n\
                                 Your changes have not been saved."
                            )),
                        },
                    );
                }
            }
            NotesMessage::CancelEdit => {
                // Reload from disk so cancelling actually discards the
                // edits, instead of showing them as if they were saved.
                if let Some(instance) = self.selected_instance.clone()
                    && let State::Launch(launch_menu) = &mut self.state
                    && matches!(launch_menu.notes, Some(InstanceNotes::Editing { .. }))
                {
                    return launch_menu.reload_notes(instance);
                }
            }
        }
        Task::none()
    }

    pub fn update_game_log(&mut self, msg: GameLogMessage) -> Task<Message> {
        match msg {
            GameLogMessage::Action(action) => {
                if let State::Launch(launch_menu) = &mut self.state
                    && let Some(logs) = &mut launch_menu.log_state
                    && !action.is_edit()
                {
                    logs.content.perform(action);
                }
            }
            GameLogMessage::Copy => {
                if let Some(instance) = self.selected_instance.as_ref()
                    && let Some(log) = self.instances.logs_get(instance)
                {
                    let text = log.log.join("");
                    let copied_msg = if self.config.c_language() == "ar" {
                        "تم نسخ السجل إلى الحافظة"
                    } else {
                        "Log copied to clipboard"
                    };
                    if let State::Launch(launch_menu) = &mut self.state {
                        launch_menu.message = Some(InfoMessage::success(copied_msg));
                    }
                    return iced::clipboard::write(text);
                }
            }
            GameLogMessage::Upload => {
                let Some(instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                let Some(log_content) = self
                    .instances
                    .logs_get(&instance)
                    .map(|log| log.log.join(""))
                else {
                    return Task::none();
                };
                if log_content.trim().is_empty() {
                    return Task::none();
                }
                // Only mark "uploading" once an upload actually starts;
                // setting it unconditionally left the button stuck
                // disabled when there was nothing to upload.
                if let State::Launch(launch_menu) = &mut self.state {
                    if launch_menu.is_uploading_mclogs {
                        return Task::none();
                    }
                    launch_menu.is_uploading_mclogs = true;
                }
                return Task::perform(
                    crate::mclog_upload::upload_log(log_content, instance),
                    |res| GameLogMessage::Uploaded(res.strerr()).into(),
                );
            }
            GameLogMessage::Uploaded(res) => {
                if let State::Launch(launch_menu) = &mut self.state {
                    launch_menu.is_uploading_mclogs = false;
                }
                match res {
                    Ok(url) => {
                        self.state = State::LogUploadResult { url };
                    }
                    Err(error) => {
                        self.state = State::Error {
                            error: format!("Failed to upload log: {error}"),
                        };
                    }
                }
            }
        }
        Task::none()
    }

    pub fn update_mod_description(&mut self, msg: ModDescriptionMessage) -> Task<Message> {
        match msg {
            ModDescriptionMessage::Open(mod_id) => {
                // Load metadata/details
                let id = mod_id.clone();
                let (load_details, h1) =
                    Task::perform(async move { store::get_info(&id).await }, |res| {
                        ModDescriptionMessage::LoadedDetails(res.strerr()).into()
                    })
                    .abortable();

                // Load long description (HTML/Markdown)
                let id = mod_id.clone();
                let (load_description, h2) =
                    Task::perform(async move { store::get_description(id).await }, |res| {
                        ModDescriptionMessage::LoadedDescription(res.map(|n| n.1).strerr()).into()
                    })
                    .abortable();

                self.state = State::ModDescription(MenuModDescription {
                    ui_lang: self.config.c_language().to_owned(),
                    description: Ok(None),
                    details: None,
                    mod_id,
                    _handle: [h1.abort_on_drop(), h2.abort_on_drop()],
                });

                return Task::batch([load_details, load_description]);
            }
            ModDescriptionMessage::LoadedDetails(details) => match details {
                Ok(details) => {
                    if let State::ModDescription(menu) = &mut self.state {
                        menu.details = Some(details);
                    }
                }
                Err(err) => self.set_error(err),
            },
            ModDescriptionMessage::LoadedDescription(desc) => {
                if let State::ModDescription(menu) = &mut self.state {
                    menu.description = desc.map(|n| Some(MarkState::with_html_and_markdown(&n)));
                }
            }
            ModDescriptionMessage::TickDesc(update_msg) => {
                if let State::ModDescription(menu) = &mut self.state
                    && let Ok(Some(desc)) = &mut menu.description
                {
                    desc.update(update_msg);
                }
            }
        }
        Task::none()
    }
}

pub fn format_memory_bytes(bytes: u64) -> String {
    const GB: u64 = 1024 * MB;
    const MB: u64 = 1024 * KB;
    const KB: u64 = 1024;

    let b = bytes as f64;

    if bytes >= GB {
        format!("{:.2} GB", b / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", b / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", b / KB as f64)
    } else {
        format!("{bytes} bytes")
    }
}
