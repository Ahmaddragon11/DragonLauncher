use crate::{
    config::UiWindowDecorations,
    menu_renderer::tr,
    state::{AutoSaveKind, Launcher, LauncherSettingsMessage, LauncherSettingsTab, Message, State},
};
use iced::Task;
use ql_core::IntoStringError;

impl Launcher {
    pub fn update_launcher_settings(&mut self, msg: LauncherSettingsMessage) -> Task<Message> {
        let lang = self.config.c_language().to_owned();
        match msg {
            LauncherSettingsMessage::ThemePicked(theme) => {
                self.config.ui_mode = Some(theme);
                self.theme.lightness = theme;
            }
            LauncherSettingsMessage::Open(tab) => {
                self.go_to_launcher_settings(tab);
            }
            LauncherSettingsMessage::ColorSchemePicked(color) => {
                self.config.ui_theme = Some(color);
                self.theme.color = color;
            }
            LauncherSettingsMessage::UiScale(scale) => {
                if let State::LauncherSettings(menu) = &mut self.state {
                    menu.temp_scale = scale;
                }
            }
            LauncherSettingsMessage::UiOpacity(opacity) => {
                self.config.ui.get_or_insert_default().window_opacity = opacity;
                self.theme.alpha = opacity;
            }
            LauncherSettingsMessage::UiScaleApply => {
                if let State::LauncherSettings(menu) = &self.state {
                    self.config.ui_scale = Some(menu.temp_scale);
                    self.autosave.remove(&AutoSaveKind::LauncherConfig);
                }
            }
            LauncherSettingsMessage::UiIdleFps(fps) => {
                debug_assert!(fps > 0.0);
                self.config.ui.get_or_insert_default().idle_fps = Some(fps as u64);
            }
            LauncherSettingsMessage::ClearJavaInstalls => {
                self.state = State::ConfirmAction {
                    msg1: tr(
                        &lang,
                        "delete auto-installed Java files",
                        "حذف ملفات Java المثبّتة تلقائيًا",
                    )
                    .to_owned(),
                    msg2: tr(
                        &lang,
                        "They will get reinstalled automatically as needed.\nNote: This does take a while to redownload.",
                        "سيتم إعادة تنزيلها تلقائيًا عند الحاجة.\nملاحظة: قد يستغرق إعادة التنزيل بعض الوقت.",
                    )
                    .to_owned(),
                    yes: LauncherSettingsMessage::ClearJavaInstallsConfirm.into(),
                    no: LauncherSettingsMessage::Open(LauncherSettingsTab::Launcher).into(),
                };
            }

            LauncherSettingsMessage::ClearJavaInstallsConfirm => {
                return Task::perform(ql_instances::delete_java_installs(), |()| {
                    LauncherSettingsMessage::Open(LauncherSettingsTab::Launcher).into()
                });
            }
            LauncherSettingsMessage::CleanAssets => {
                return Task::perform(ql_core::clean::assets_dir(), |r| {
                    LauncherSettingsMessage::CleanAssetsFinished(r.strerr()).into()
                });
            }
            LauncherSettingsMessage::CleanAssetsFinished(r) => match r {
                Ok(b) => {
                    if let State::LauncherSettings(menu) = &mut self.state {
                        menu.outmsg = Some(super::format_memory_bytes(b));
                        menu.outmsg_at = crate::state::SettingsOutmsg::Assets;
                    }
                }
                Err(err) => self.set_error(err),
            },
            LauncherSettingsMessage::CleanLibraries => {
                return Task::perform(ql_core::clean::libraries_dir(), |r| {
                    LauncherSettingsMessage::CleanLibrariesFinished(r.strerr()).into()
                });
            }
            LauncherSettingsMessage::CleanLibrariesFinished(r) => match r {
                Ok(b) => {
                    if let State::LauncherSettings(menu) = &mut self.state {
                        menu.outmsg = Some(super::format_memory_bytes(b));
                        menu.outmsg_at = crate::state::SettingsOutmsg::Libraries;
                    }
                }
                Err(err) => self.set_error(err),
            },
            LauncherSettingsMessage::ClearDownloadCache => {
                return Task::perform(ql_core::clean::clear_cache_dir(), |r| {
                    LauncherSettingsMessage::ClearDownloadCacheDone(r.strerr()).into()
                });
            }
            LauncherSettingsMessage::ClearDownloadCacheDone(res) => match res {
                Ok(b) => {
                    if let State::LauncherSettings(menu) = &mut self.state {
                        menu.outmsg = Some(super::format_memory_bytes(b));
                        menu.outmsg_at = crate::state::SettingsOutmsg::Cache;
                    }
                }
                Err(err) => self.set_error(err),
            },
            LauncherSettingsMessage::ToggleAntialiasing(t) => {
                self.config.ui_antialiasing = Some(t);
            }
            LauncherSettingsMessage::ToggleWindowSize(t) => {
                self.config.c_window().save_window_size = t;
            }
            LauncherSettingsMessage::ToggleInstanceRemembering(t) => {
                let persistent = self.config.c_persistent();
                persistent.selected_remembered = t;
                if !t {
                    persistent.selected_instance = None;
                    persistent.selected_instance_kind = None;
                }
            }
            LauncherSettingsMessage::ToggleModUpdateChangelog(t) => {
                self.config.c_persistent().write_mod_update_changelog = t;
            }
            LauncherSettingsMessage::ToggleCaching(t) => {
                self.config.do_cache = t;
            }
            LauncherSettingsMessage::AfterLaunchBehaviorChanged(behavior) => {
                self.config.ui.get_or_insert_default().after_game_opens = behavior;
                self.autosave.remove(&AutoSaveKind::LauncherConfig);
            }
            LauncherSettingsMessage::DefaultMinecraftWidthChanged(input) => {
                self.config.c_global().window_width = input.trim().parse::<u32>().ok();
            }
            LauncherSettingsMessage::DefaultMinecraftHeightChanged(input) => {
                self.config.c_global().window_height = input.trim().parse::<u32>().ok();
            }
            LauncherSettingsMessage::GlobalJavaArgs(msg) => {
                let split = self.should_split_args();
                msg.apply(self.config.extra_java_args.get_or_insert_default(), split);
            }
            LauncherSettingsMessage::GlobalPreLaunchPrefix(msg) => {
                let split = self.should_split_args();
                msg.apply(
                    self.config
                        .c_global()
                        .pre_launch_prefix
                        .get_or_insert_default(),
                    split,
                );
            }
            LauncherSettingsMessage::GlobalEnvVars(msg) => {
                let split = self.should_split_args();
                msg.apply(
                    self.config.c_global().env_vars.get_or_insert_default(),
                    split,
                );
            }
            LauncherSettingsMessage::ToggleWindowDecorations(b) => {
                let decor = if b {
                    UiWindowDecorations::default()
                } else {
                    UiWindowDecorations::System
                };
                self.config.ui.get_or_insert_default().window_decorations = decor;
            }
            LauncherSettingsMessage::LoadedSystemTheme(mode) => {
                self.theme.system_dark_mode = mode == dark_light::Mode::Dark;
            }
            LauncherSettingsMessage::LanguagePicked(lang) => {
                self.config.ui.get_or_insert_default().language = Some(lang);
                self.autosave.remove(&AutoSaveKind::LauncherConfig);
            }
            LauncherSettingsMessage::InstallSelf => {
                return Task::perform(crate::self_install::install_self(true, true), |r| {
                    LauncherSettingsMessage::InstallSelfDone(r).into()
                });
            }
            LauncherSettingsMessage::InstallSelfDone(res) => match res {
                Ok(path) => {
                    if let State::LauncherSettings(menu) = &mut self.state {
                        menu.outmsg = Some(if lang == "ar" {
                            format!("تم التثبيت وتحديث الاختصارات ({})", path.display())
                        } else {
                            format!("Installed & updated shortcuts ({})", path.display())
                        });
                        menu.outmsg_at = crate::state::SettingsOutmsg::Install;
                    }
                }
                Err(err) => self.set_error(err),
            },
            LauncherSettingsMessage::RefreshShortcuts => {
                return Task::perform(
                    async move {
                        let exe = std::env::current_exe()
                            .map_err(|e| format!("Could not resolve executable: {e}"))?;
                        crate::self_install::refresh_shortcuts(&exe, true, true).await
                    },
                    |r| LauncherSettingsMessage::RefreshShortcutsDone(r).into(),
                );
            }
            LauncherSettingsMessage::RefreshShortcutsDone(res) => match res {
                Ok(()) => {
                    if let State::LauncherSettings(menu) = &mut self.state {
                        menu.outmsg = Some(
                            tr(
                                &lang,
                                "Desktop & Start Menu shortcuts and icon refreshed!",
                                "تم تحديث اختصارات سطح المكتب وقائمة ابدأ والأيقونة!",
                            )
                            .to_owned(),
                        );
                        menu.outmsg_at = crate::state::SettingsOutmsg::Install;
                    }
                }
                Err(err) => self.set_error(err),
            },
            LauncherSettingsMessage::ToggleAutostart(enabled) => {
                let exe = crate::self_install::install_exe_path()
                    .filter(|p| p.exists())
                    .or_else(|| std::env::current_exe().ok());
                if let Some(exe) = exe {
                    match crate::self_install::set_autostart(enabled, &exe) {
                        Ok(()) => {
                            if let State::LauncherSettings(menu) = &mut self.state {
                                menu.autostart_enabled = enabled;
                            }
                        }
                        Err(err) => self.set_error(err),
                    }
                }
            }
            LauncherSettingsMessage::Rpc(msg) => return self.update_rpc(msg),
        }
        Task::none()
    }
}
