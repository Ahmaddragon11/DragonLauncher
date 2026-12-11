use std::process::ExitStatus;

use iced::Task;
use ql_auth::AccountData;
use ql_core::{
    Instance, InstanceKind, IntoStringError, LaunchedProcess, err, info, pt,
    read_log::{Diagnostic, ReadError},
};

use crate::{
    config::{AfterLaunchBehavior, sidebar::SidebarSelection},
    message_handler::{SIDEBAR_LIMIT_LEFT, SIDEBAR_LIMIT_RIGHT},
    state::{
        AutoSaveKind, DuplicateInstanceMessage, InfoMessage, LaunchMessage, LaunchModal, LaunchTab,
        Launcher, MainMenuMessage, MenuDuplicateInstance, Message, ProgressBar, SidebarMessage,
        State,
    },
};

impl Launcher {
    pub fn update_launch(&mut self, msg: LaunchMessage) -> Task<Message> {
        match msg {
            LaunchMessage::GameExited(Err(err)) => {
                self.set_error(err);
                Task::none()
            }
            LaunchMessage::GameExited(Ok((status, instance, diagnostic))) => {
                self.set_game_exited(status, &instance, diagnostic)
            }
            LaunchMessage::Start => self.launch_start(),
            LaunchMessage::End(result) => self.finish_launching(result),
            LaunchMessage::Kill => {
                let Some(instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                self.instances.terminate_instance(instance)
            }
        }
    }

    fn launch_start(&mut self) -> Task<Message> {
        let Some(selected_instance) = &self.selected_instance else {
            return Task::none();
        };
        if self.instances.is_running(selected_instance) {
            return Task::none();
        }
        if self.is_launching_game {
            // A launch (or the account refresh done for it) is already in
            // flight; ignore repeated Play clicks / Ctrl+Enter presses
            // instead of starting a second launch.
            return Task::none();
        }
        self.instances.logs_clear(selected_instance);

        match selected_instance.kind {
            InstanceKind::Client => {
                if self.accounts.has_selected_offline()
                    && (self.config.username.is_empty() || self.config.username.contains(' '))
                {
                    let is_ar = self.config.c_language() == "ar";
                    let text = if self.config.username.is_empty() {
                        if is_ar {
                            "أدخل اسم مستخدم أولًا للعب بدون إنترنت."
                        } else {
                            "Enter a username first to play offline."
                        }
                    } else if is_ar {
                        "لا يمكن أن يحتوي اسم المستخدم على مسافات."
                    } else {
                        "Your offline username can't contain spaces."
                    };
                    if let State::Launch(menu) = &mut self.state {
                        menu.message = Some(InfoMessage::error(text));
                    } else {
                        self.pending_info_message = Some(InfoMessage::error(text));
                    }
                    return Task::none();
                }

                self.is_launching_game = true;
                let account_data = self.accounts.get_selected_data();
                // If the user is loading an existing login from disk
                // then first refresh the tokens
                if let Some(account) = &account_data
                    && (account.access_token.is_none() || account.needs_refresh)
                {
                    return self.account_refresh(account);
                }
                // Or, if the account is already refreshed/freshly added,
                // directly launch the game
                self.launch_game(account_data)
            }
            InstanceKind::Server => {
                self.is_launching_game = true;
                let (sender, receiver) = std::sync::mpsc::channel();
                self.java_recv = Some(ProgressBar::with_recv(receiver));
                self.library_recv = None;

                let server = selected_instance.name.clone();
                Task::perform(ql_servers::run(server, Some(sender)), |n| {
                    LaunchMessage::End(n.strerr()).into()
                })
            }
        }
    }

    pub fn launch_game(&mut self, account_data: Option<AccountData>) -> Task<Message> {
        let Some(instance) = self.selected_instance.as_ref() else {
            self.is_launching_game = false;
            return Task::none();
        };
        let username = if let Some(account_data) = &account_data {
            // Logged in account
            account_data.nice_username.clone()
        } else {
            // Offline username
            self.config.username.clone()
        };

        let (sender, receiver) = std::sync::mpsc::channel();
        self.java_recv = Some(ProgressBar::with_recv(receiver));

        let (library_sender, library_receiver) = std::sync::mpsc::channel();
        self.library_recv = Some(ProgressBar::with_recv(library_receiver));

        let global_settings = self.config.global_settings.clone();
        let extra_java_args = self.config.extra_java_args.clone().unwrap_or_default();

        let instance_name = instance.name.clone();
        Task::perform(
            ql_instances::launch(
                instance_name,
                username,
                Some(sender),
                Some(library_sender),
                account_data,
                global_settings,
                extra_java_args,
            ),
            |n| LaunchMessage::End(n.strerr()).into(),
        )
    }

    fn set_game_exited(
        &mut self,
        status: ExitStatus,
        instance: &Instance,
        diagnostic: Option<Diagnostic>,
    ) -> Task<Message> {
        let kind = if instance.is_server() {
            "Server"
        } else {
            "Game"
        };
        info!("Game exited ({status})");

        let has_crashed = !status.success();
        if has_crashed {
            self.instances.logs_set_crashed(instance);
        }

        let crash_message = if has_crashed {
            let mut msg = format!("{kind} crashed! ({status})\nCheck \"Logs\" for more info");
            if let Some(diag) = diagnostic {
                msg.push_str("\n\n");
                msg.push_str(&diag.to_string());
            }
            Some(InfoMessage::error(msg))
        } else {
            None
        };

        let log_state = if let State::Launch(menu) = &mut self.state {
            if let Some(message) = crash_message {
                menu.message = Some(message);
            }

            &mut menu.log_state
        } else {
            // The user navigated away while the game was running, so show the
            // crash message when they next return to the launch screen.
            if let Some(message) = crash_message {
                self.pending_info_message = Some(message);
            }

            &mut None
        };

        self.instances.instance_voluntarily_exited(
            instance,
            log_state,
            self.selected_instance.as_ref(),
        );

        self.rpc_game_update(instance.clone(), true)
    }

    fn finish_launching(&mut self, result: Result<LaunchedProcess, String>) -> Task<Message> {
        self.java_recv = None;
        self.library_recv = None;
        self.is_launching_game = false;

        let child = match result {
            Ok(c) => c,
            Err(err) => {
                self.set_error(err);
                return Task::none();
            }
        };

        let sender = self.instances.instance_launched(child.clone());

        let censors = self.accounts.censors();

        let instance = child.instance.clone();
        let version_presence_task = self.rpc_game_update(instance.clone(), false);

        let log_task = Task::perform(
            async move {
                let result = child.read_logs(censors, Some(sender)).await;
                let default_output = Ok((ExitStatus::default(), instance, None));

                match result {
                    Some(Err(ReadError::Io(io)))
                        if io.kind() == std::io::ErrorKind::InvalidData =>
                    {
                        err!("Minecraft log contains invalid unicode! Stopping logs");
                        pt!("The game will continue to run");
                        default_output
                    }
                    Some(result) => result.strerr(),
                    None => default_output,
                }
            },
            |n| LaunchMessage::GameExited(n).into(),
        );

        match self.config.c_after_launch_behavior() {
            AfterLaunchBehavior::DoNothing => {}
            AfterLaunchBehavior::CloseLauncher => {
                ql_core::logger_finish();
                return self.close_launcher();
            }
            AfterLaunchBehavior::MinimizeLauncher => {
                let minimize_task =
                    iced::window::get_latest().and_then(|id| iced::window::minimize(id, true));
                return Task::batch([log_task, minimize_task, version_presence_task]);
            }
        }

        Task::batch([log_task, version_presence_task])
    }

    pub fn update_main_menu(&mut self, msg: MainMenuMessage) -> Task<Message> {
        match msg {
            MainMenuMessage::ChangeTab(tab) => {
                // UX tweak: dragging instance to tab will open tab for that instance
                if let State::Launch(menu) = &mut self.state {
                    let modal = &mut menu.modal;

                    if let Some(LaunchModal::SDragging {
                        being_dragged: SidebarSelection::Instance(name, kind),
                        ..
                    }) = modal
                        && self.selected_instance.is_none()
                    {
                        self.selected_instance = Some(Instance::new(name, *kind));
                    }
                    *modal = None;
                }

                self.load_edit_instance(Some(tab));
                if let LaunchTab::Log = tab {
                    self.load_logs();
                }
            }
            MainMenuMessage::Modal(modal) => {
                if let State::Launch(menu) = &mut self.state {
                    let t = if let Some(LaunchModal::SRenamingFolder(_, _, _)) = &modal {
                        iced::widget::text_input::focus("MenuLaunch:rename_folder")
                    } else {
                        Task::none()
                    };
                    menu.modal = match (&modal, &menu.modal) {
                        // Unset if you click on it again
                        (
                            Some(LaunchModal::InstanceOptions),
                            Some(LaunchModal::InstanceOptions),
                        ) => None,
                        _ => modal.clone(),
                    };
                    return t;
                }
            }
            MainMenuMessage::InstanceSelected(inst) => {
                self.selected_instance = Some(inst);
                return self.on_selecting_instance();
            }
            MainMenuMessage::UsernameSet(username) => {
                self.config.username = username;
                self.autosave.remove(&AutoSaveKind::LauncherConfig);
            }
            MainMenuMessage::ToggleSidebar => {
                if let State::Launch(menu) = &mut self.state {
                    menu.sidebar_collapsed = !menu.sidebar_collapsed;
                }
            }
            MainMenuMessage::SetInfoMessage(msg) => {
                if let State::Launch(menu) = &mut self.state {
                    menu.message = msg;
                } else {
                    self.pending_info_message = msg;
                }
            }
        }
        Task::none()
    }

    fn sidebar_update_state(&mut self) {
        self.hide_submenu();
        self.config.c_sidebar().fix();
        self.autosave.remove(&AutoSaveKind::LauncherConfig);
    }

    pub fn update_sidebar(&mut self, message: SidebarMessage) -> Task<Message> {
        match message {
            SidebarMessage::Resize(ratio) => {
                if let State::Launch(menu) = &mut self.state {
                    let window_width = self.window_state.size.0.max(1.0);
                    // `ratio` is the left pane's fraction; in RTL the sidebar
                    // is the right pane, so invert to get its width fraction.
                    let sidebar_ratio = if menu.sidebar_rtl { 1.0 - ratio } else { ratio };
                    let sidebar_px = sidebar_ratio * window_width;
                    let max_px = (window_width - SIDEBAR_LIMIT_RIGHT).max(SIDEBAR_LIMIT_LEFT);
                    menu.resize_sidebar(
                        (sidebar_px.clamp(SIDEBAR_LIMIT_LEFT, max_px) / window_width)
                            .clamp(0.1, 0.8),
                    );
                }
            }
            SidebarMessage::Scroll(scroll) => {
                if let State::Launch(menu) = &mut self.state {
                    menu.sidebar_scroll = scroll;
                }
            }
            SidebarMessage::NewFolder(at_position) => {
                let default_name = if self.config.c_language() == "ar" {
                    "مجلد جديد"
                } else {
                    "New Folder"
                };
                let folder_id = self
                    .config
                    .c_sidebar()
                    .new_folder_at(at_position, default_name);
                self.sidebar_update_state();
                if let State::Launch(menu) = &mut self.state {
                    menu.modal = Some(LaunchModal::SRenamingFolder(
                        folder_id,
                        default_name.to_owned(),
                        true,
                    ));
                    return iced::widget::text_input::focus("MenuLaunch:rename_folder");
                }
            }
            SidebarMessage::NewSubfolder(parent_id) => {
                let default_name = if self.config.c_language() == "ar" {
                    "مجلد فرعي"
                } else {
                    "Subfolder"
                };
                let folder_id = self
                    .config
                    .c_sidebar()
                    .new_subfolder(parent_id, default_name);
                self.sidebar_update_state();
                if let State::Launch(menu) = &mut self.state {
                    menu.modal = Some(LaunchModal::SRenamingFolder(
                        folder_id,
                        default_name.to_owned(),
                        true,
                    ));
                    return iced::widget::text_input::focus("MenuLaunch:rename_folder");
                }
            }
            SidebarMessage::DeleteFolder(folder) => {
                self.config.c_sidebar().delete_folder(folder);
                self.sidebar_update_state();
            }
            SidebarMessage::ToggleFolderVisibility(id) => {
                let sidebar = self.config.c_sidebar();
                sidebar.toggle_visibility(id);
                self.sidebar_update_state();
            }
            SidebarMessage::SetAllExpanded(expanded) => {
                self.config.c_sidebar().set_all_folders_expanded(expanded);
                self.sidebar_update_state();
            }
            SidebarMessage::CopyInstance(inst) => {
                let name = inst.get_name().to_owned();
                self.instance_clipboard = Some(inst);
                self.hide_submenu();
                let msg = if self.config.c_language() == "ar" {
                    format!("تم نسخ «{name}» — انقر بزر الفأرة الأيمن على أي مجلد أو القائمة للصقها")
                } else {
                    format!("Copied \"{name}\" — right-click a folder or sidebar to Paste")
                };
                if let State::Launch(menu) = &mut self.state {
                    menu.message = Some(InfoMessage::success(msg));
                }
            }
            SidebarMessage::PasteInstance(target_folder) => {
                self.hide_submenu();
                if let Some(source) = self.instance_clipboard.clone() {
                    return self.update_duplicate_instance(DuplicateInstanceMessage::Open {
                        source,
                        target_folder,
                    });
                }
            }
            SidebarMessage::DragDrop(location) => {
                if let State::Launch(menu) = &mut self.state
                    && let Some(LaunchModal::SDragging { being_dragged, .. }) = &mut menu.modal
                {
                    self.config.c_sidebar().drag_drop(being_dragged, location);
                }
                self.sidebar_update_state();
            }
            SidebarMessage::DragHover { location, entered } => {
                if let State::Launch(menu) = &mut self.state
                    && let Some(LaunchModal::SDragging { dragged_to, .. }) = &mut menu.modal
                {
                    if entered {
                        *dragged_to = Some(location);
                    } else if dragged_to.as_ref().is_some_and(|n| *n == location) {
                        *dragged_to = None;
                    }
                }
            }
            SidebarMessage::FolderRenameConfirm => {
                if let State::Launch(menu) = &mut self.state
                    && let Some(LaunchModal::SRenamingFolder(id, name, is_creating)) =
                        &mut menu.modal
                {
                    let trimmed = name.trim();
                    let final_name = if trimmed.is_empty() && *is_creating {
                        if self.config.c_language() == "ar" {
                            "مجلد جديد"
                        } else {
                            "New Folder"
                        }
                    } else {
                        trimmed
                    };
                    if !final_name.is_empty() {
                        self.config
                            .c_sidebar()
                            .rename(&SidebarSelection::Folder(*id), final_name);
                    }
                    self.hide_submenu();
                }
                self.sidebar_update_state();
            }
        }
        Task::none()
    }

    pub fn update_duplicate_instance(
        &mut self,
        message: DuplicateInstanceMessage,
    ) -> Task<Message> {
        match message {
            DuplicateInstanceMessage::Open {
                source,
                target_folder,
            } => {
                let existing = self.instances.list_get(source.kind).unwrap_or(&[]);
                let suggested = suggest_copy_name(source.get_name(), existing);
                self.state = State::DuplicateInstance(MenuDuplicateInstance {
                    ui_lang: self.config.c_language().to_owned(),
                    source,
                    new_name: suggested,
                    copy_mods: true,
                    copy_configs: true,
                    copy_worlds: false,
                    copy_packs: true,
                    copy_screenshots: false,
                    target_folder,
                    is_copying: false,
                });
            }
            DuplicateInstanceMessage::NameInput(name) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.new_name = name;
                }
            }
            DuplicateInstanceMessage::ToggleMods(b) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.copy_mods = b;
                }
            }
            DuplicateInstanceMessage::ToggleConfigs(b) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.copy_configs = b;
                }
            }
            DuplicateInstanceMessage::ToggleWorlds(b) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.copy_worlds = b;
                }
            }
            DuplicateInstanceMessage::TogglePacks(b) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.copy_packs = b;
                }
            }
            DuplicateInstanceMessage::ToggleScreenshots(b) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.copy_screenshots = b;
                }
            }
            DuplicateInstanceMessage::TargetFolder(folder) => {
                if let State::DuplicateInstance(menu) = &mut self.state {
                    menu.target_folder = folder;
                }
            }
            DuplicateInstanceMessage::Start => {
                let State::DuplicateInstance(menu) = &mut self.state else {
                    return Task::none();
                };
                if menu.is_copying {
                    return Task::none();
                }
                let new_name = menu.new_name.trim().to_owned();
                if new_name.is_empty()
                    || new_name.chars().any(|c| {
                        matches!(
                            c,
                            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'
                        )
                    })
                {
                    return Task::none();
                }
                let source = menu.source.clone();
                let target_inst = Instance::new(&new_name, source.kind);
                let src_dir = source.get_instance_path();
                let dst_dir = target_inst.get_instance_path();
                if dst_dir.exists() {
                    return Task::none();
                }

                let copy_mods = menu.copy_mods;
                let copy_configs = menu.copy_configs;
                let copy_worlds = menu.copy_worlds;
                let copy_packs = menu.copy_packs;
                let copy_screenshots = menu.copy_screenshots;
                let target_folder = menu.target_folder;

                menu.is_copying = true;
                self.pending_instance_placement = Some((
                    new_name.clone(),
                    source.kind,
                    target_folder,
                    Some(source.clone()),
                ));

                return Task::perform(
                    async move {
                        let mc_root = if source.is_server() {
                            src_dir.clone()
                        } else {
                            src_dir.join(".minecraft")
                        };

                        // Always skip transient logs and cache dirs for clean fast copies
                        let mut exceptions = vec![
                            mc_root.join("logs"),
                            mc_root.join("crash-reports"),
                            mc_root.join(".cache"),
                        ];
                        if !copy_mods {
                            exceptions.push(mc_root.join("mods"));
                            exceptions.push(mc_root.join("mod_index.json"));
                        }
                        if !copy_configs {
                            exceptions.push(mc_root.join("config"));
                            exceptions.push(mc_root.join("options.txt"));
                            exceptions.push(mc_root.join("optionsof.txt"));
                            exceptions.push(mc_root.join("servers.dat"));
                        }
                        if !copy_worlds {
                            exceptions.push(mc_root.join("saves"));
                        }
                        if !copy_packs {
                            exceptions.push(mc_root.join("resourcepacks"));
                            exceptions.push(mc_root.join("texturepacks"));
                            exceptions.push(mc_root.join("shaderpacks"));
                            exceptions.push(mc_root.join("datapacks"));
                        }
                        if !copy_screenshots {
                            exceptions.push(mc_root.join("screenshots"));
                        }

                        ql_core::file_utils::copy_dir_recursive_ext(&src_dir, &dst_dir, &exceptions)
                            .await
                            .map(|()| target_inst)
                            .strerr()
                    },
                    |r| DuplicateInstanceMessage::Done(r).into(),
                );
            }
            DuplicateInstanceMessage::Done(res) => match res {
                Ok(new_inst) => {
                    let kind = new_inst.kind;
                    let name = new_inst.get_name().to_owned();
                    let p = self.config.c_persistent();
                    p.selected_instance = Some(name.clone().into());
                    p.selected_instance_kind = Some(kind);
                    self.selected_instance = Some(new_inst);
                    self.autosave.remove(&AutoSaveKind::LauncherConfig);
                    let msg = if self.config.c_language() == "ar" {
                        format!("تم إنشاء النسخة «{name}» بنجاح!")
                    } else {
                        format!("Duplicated instance \"{name}\"!")
                    };
                    let reload_task = Task::perform(
                        crate::state::get_entries(kind),
                        Message::CoreListLoaded,
                    );
                    let main_task = self.go_to_main_menu(Some(InfoMessage::success(msg)));
                    return Task::batch([reload_task, main_task]);
                }
                Err(err) => {
                    self.pending_instance_placement = None;
                    self.set_error(err);
                }
            },
        }
        Task::none()
    }
}

fn suggest_copy_name(base: &str, existing: &[String]) -> String {
    let candidate = format!("{base} (Copy)");
    if !existing.iter().any(|n| n.eq_ignore_ascii_case(&candidate)) {
        return candidate;
    }
    for n in 2..=99 {
        let candidate = format!("{base} (Copy {n})");
        if !existing.iter().any(|e| e.eq_ignore_ascii_case(&candidate)) {
            return candidate;
        }
    }
    format!("{base}-copy")
}
