use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::InstanceKind;

use crate::{
    DEBUG_LOG_BUTTON_HEIGHT,
    config::UiWindowDecorations,
    icons,
    menu_renderer::{
        Element, FONT_MONO, tooltip, tr, view_account_login, view_changelog, view_confirm,
        view_error, view_log_upload_result,
    },
    state::{
        Launcher, MenuCreateInstance, MenuCreateInstanceChoosing, Message, State, WindowMessage,
    },
    stylesheet::{color::Color, styles::LauncherTheme, widgets::StyleButton},
};
#[cfg(feature = "auto_update")]
use crate::state::LauncherUpdateState;

impl Launcher {
    pub fn view(&'_ self) -> Element<'_> {
        let round = !self.config.uses_system_decorations();
        let toggler = tooltip(
            widget::button(row![
                widget::horizontal_space(),
                widget::text(if self.is_log_open { "v" } else { "^" }).size(10),
                widget::horizontal_space()
            ])
            .padding(0)
            .height(DEBUG_LOG_BUTTON_HEIGHT)
            .style(move |n: &LauncherTheme, status| {
                let round = round && !self.is_log_open;
                n.style_button(
                    status,
                    StyleButton::SemiExtraDark([false, false, round, round]),
                )
            })
            .on_press(Message::CoreLogToggle),
            widget::text(if self.is_log_open {
                tr(
                    self.config.c_language(),
                    "Close launcher log",
                    "إغلاق سجل اللانشر",
                )
            } else {
                tr(
                    self.config.c_language(),
                    "Open launcher debug log (troubleshooting)",
                    "فتح سجل تصحيح اللانشر (استكشاف الأخطاء)",
                )
            })
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
            widget::tooltip::Position::Top,
        );

        let view = column![column![self.view_menu()].height(Length::Fill)]
            .push_maybe(self.view_update_banner())
            .push(row![toggler].push_maybe(self.is_log_open.then(|| {
                widget::button(
                    widget::text(tr(self.config.c_language(), "Copy Log", "نسخ السجل"))
                        .size(10)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([0, 6])
                .height(DEBUG_LOG_BUTTON_HEIGHT)
                .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::FlatDark))
                .on_press(Message::CoreCopyLog)
            })))
            .push_maybe(self.is_log_open.then(|| {
                const TEXT_SIZE: f32 = 12.0;

                Self::view_launcher_log(
                    ql_core::print::get(),
                    TEXT_SIZE,
                    self.log_scroll,
                    Message::CoreLogScroll,
                    Message::CoreLogScrollAbsolute,
                    |(msg, kind)| {
                        row![
                            widget::rich_text![widget::span(kind.to_string()).color(match kind {
                                ql_core::LogType::Info => iced::Color::from_rgb8(0xf9, 0xe2, 0xaf),
                                ql_core::LogType::Error => iced::Color::from_rgb8(0xe3, 0x44, 0x59),
                                ql_core::LogType::Point => iced::Color::from_rgb8(128, 128, 128),
                            })]
                            .size(12)
                            .font(FONT_MONO),
                            widget::text!(" {msg}").font(FONT_MONO).size(12)
                        ]
                        .width(Length::Fill)
                        .into()
                    },
                    |(msg, kind)| format!("{kind} {msg}"),
                )
            }));

        let main_view: Element<'_> = view.into();
        if let Some(started) = self.splash_started {
            return widget::stack!(main_view, self.view_splash_screen(started)).into();
        }
        main_view
    }

    fn view_splash_screen(&'_ self, started: std::time::Instant) -> Element<'_> {
        let lang = self.config.c_language();
        let elapsed = started.elapsed().as_secs_f32();
        let raw_t = (elapsed / 1.55).clamp(0.0, 1.0);
        // Smooth cubic ease-out progress fill
        let eased = 1.0 - (1.0 - raw_t).powi(3);
        let phase = LauncherTheme::pulse_wave(self.tick_timer);
        let dots = LauncherTheme::anim_wave_dots(self.tick_timer);

        let logo_frame = widget::container(
            widget::image(crate::menu_renderer::IMG_LOGO.clone()).width(96),
        )
        .padding(18)
        .style(move |t: &LauncherTheme| {
            let mut s = t.style_card_pulse(phase);
            s.background = Some(iced::Background::Color(t.get(Color::Dark)));
            s.border.radius = 24.0.into();
            s
        });

        let version_badge = widget::container(
            widget::text(format!("v{}", ql_core::LAUNCHER_VERSION_NAME))
                .size(12)
                .font(FONT_MONO),
        )
        .padding([3, 10])
        .style(LauncherTheme::style_badge);

        let card = widget::container(
            column![
                logo_frame,
                row![
                    widget::text("DragonLauncher")
                        .size(28)
                        .style(|t: &LauncherTheme| t.style_text(Color::White)),
                    version_badge,
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                widget::text(tr(
                    lang,
                    "Fast · Modern · Crafted for Minecraft",
                    "سريع · عصري · مصمّم لماين كرافت",
                ))
                .size(13)
                .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(8),
                widget::container(widget::progress_bar(0.0..=1.0, eased).height(7))
                    .width(260),
                row![
                    widget::text(tr(lang, "Starting up", "جارٍ تشغيل اللانشر"))
                        .size(11)
                        .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(dots)
                        .size(11)
                        .font(FONT_MONO)
                        .style(|t: &LauncherTheme| widget::text::Style {
                            color: Some(t.accent_primary()),
                        }),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                widget::Space::with_height(6),
                widget::text(tr(
                    lang,
                    "Click anywhere to skip",
                    "انقر في أي مكان للمتابعة فورًا",
                ))
                .size(10)
                .style(|t: &LauncherTheme| t.style_text(Color::Mid))
                .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .padding(36)
        .style(|t: &LauncherTheme| {
            let mut s = t.style_card_accent();
            s.background = Some(iced::Background::Color(t.get(Color::Dark)));
            s.border.radius = 20.0.into();
            s
        });

        widget::mouse_area(
            widget::container(card)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark)),
        )
        .on_press(Message::SplashDismiss)
        .into()
    }

    #[cfg(feature = "auto_update")]
    fn view_update_banner(&'_ self) -> Option<Element<'_>> {
        let lang = self.config.c_language();
        let phase = LauncherTheme::pulse_wave(self.tick_timer);
        let dots = LauncherTheme::anim_wave_dots(self.tick_timer);

        let card: Element<'_> = match &self.update_state {
            LauncherUpdateState::Idle => return None,
            LauncherUpdateState::Checking => {
                if !self.manual_update_check {
                    return None;
                }
                widget::container(
                    row![
                        widget::text(dots)
                            .size(12)
                            .font(FONT_MONO)
                            .style(|t: &LauncherTheme| widget::text::Style {
                                color: Some(t.accent_primary()),
                            }),
                        widget::text(tr(
                            lang,
                            "Checking GitHub for the latest DragonLauncher release...",
                            "جارٍ التحقق من وجود إصدار أحدث لـ DragonLauncher على GitHub...",
                        ))
                        .size(13)
                        .style(|t: &LauncherTheme| t.style_text(Color::Light))
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([10, 16])
                .width(Length::Fill)
                .style(LauncherTheme::style_card)
                .into()
            }
            LauncherUpdateState::Downloading {
                tag,
                asset_size,
                release_url,
            } => {
                let size_str = if *asset_size > 0 {
                    format!(" · {:.1} MB", *asset_size as f64 / (1024.0 * 1024.0))
                } else {
                    String::new()
                };
                let msg = if lang == "ar" {
                    format!("جارٍ تنزيل تحديث DragonLauncher ({tag}{size_str}) في الخلفية...")
                } else {
                    format!("Downloading DragonLauncher {tag}{size_str} in the background...")
                };
                widget::container(
                    column![
                        row![
                            icons::download_s(14).style(|t: &LauncherTheme| widget::text::Style {
                                color: Some(t.accent_primary()),
                            }),
                            widget::text(msg)
                                .size(13)
                                .style(|t: &LauncherTheme| t.style_text(Color::White))
                                .shaping(widget::text::Shaping::Advanced),
                            widget::horizontal_space(),
                            widget::button(
                                widget::text(tr(lang, "Release Notes", "ملاحظات الإصدار"))
                                    .size(11)
                                    .shaping(widget::text::Shaping::Advanced),
                            )
                            .padding([4, 10])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(Message::CoreOpenLink(release_url.clone())),
                            widget::text(dots)
                                .size(12)
                                .font(FONT_MONO)
                                .style(|t: &LauncherTheme| widget::text::Style {
                                    color: Some(t.accent_primary()),
                                }),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                        widget::progress_bar(0.0..=1.0, phase).height(5),
                    ]
                    .spacing(8),
                )
                .padding([10, 16])
                .width(Length::Fill)
                .style(move |t: &LauncherTheme| t.style_card_pulse(phase))
                .into()
            }
            LauncherUpdateState::ReadyToInstall(staged) => {
                let title = if lang == "ar" {
                    format!("تحديث DragonLauncher جاهز للتثبيت ({})", staged.tag)
                } else {
                    format!("DragonLauncher Update Ready ({})", staged.tag)
                };
                let subtitle = tr(
                    lang,
                    "Downloaded from GitHub. Restart now to install, or wait until you close DragonLauncher?",
                    "تم التنزيل من GitHub. هل تريد إعادة التشغيل والتثبيت الآن، أم الانتظار حتى إغلاق اللانشر؟",
                );
                let restart_btn = widget::button(
                    row![
                        icons::refresh_s(13),
                        widget::text(tr(
                            lang,
                            "Restart & Install Now",
                            "إعادة التشغيل والتثبيت",
                        ))
                        .size(13)
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .padding([8, 16])
                .style(LauncherTheme::style_button_primary)
                .on_press(Message::UpdateRestartNow);

                let on_exit_btn = widget::button(
                    row![
                        icons::checkmark_s(13),
                        widget::text(tr(lang, "Install on Exit", "التثبيت عند الإغلاق"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .padding([8, 14])
                .style(LauncherTheme::style_button_glass)
                .on_press(Message::UpdateInstallOnExit);

                let notes_btn = widget::button(
                    widget::text(tr(lang, "Notes", "التفاصيل"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([8, 12])
                .style(LauncherTheme::style_button_glass)
                .on_press(Message::CoreOpenLink(staged.release_url.clone()));

                let dismiss_btn = tooltip(
                    widget::button(icons::close_s(11))
                        .padding([8, 10])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(Message::UpdateDismiss),
                    widget::text(tr(lang, "Dismiss", "تجاهل"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::tooltip::Position::Top,
                );

                widget::container(
                    row![
                        widget::container(icons::download_s(16).style(|t: &LauncherTheme| {
                            widget::text::Style {
                                color: Some(t.accent_primary()),
                            }
                        }))
                        .padding(9)
                        .style(LauncherTheme::style_card_inner),
                        column![
                            widget::text(title)
                                .size(14)
                                .style(|t: &LauncherTheme| t.style_text(Color::White))
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(subtitle)
                                .size(12)
                                .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                                .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(3)
                        .width(Length::Fill),
                        row![restart_btn, on_exit_btn, notes_btn, dismiss_btn]
                            .spacing(8)
                            .align_y(Alignment::Center)
                            .wrap(),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .padding([12, 16])
                .width(Length::Fill)
                .style(LauncherTheme::style_card_accent)
                .into()
            }
            LauncherUpdateState::InstallOnExit(staged) => {
                let msg = if lang == "ar" {
                    format!(
                        "التحديث ({}) جاهز — سيتم تثبيته تلقائيًا عند إغلاق اللانشر",
                        staged.tag
                    )
                } else {
                    format!(
                        "Update {} ready — will install automatically when you close DragonLauncher",
                        staged.tag
                    )
                };
                widget::container(
                    row![
                        widget::container(
                            row![
                                icons::checkmark_s(11),
                                widget::text(tr(lang, "Queued", "جاهز للإغلاق"))
                                    .size(11)
                                    .shaping(widget::text::Shaping::Advanced),
                            ]
                            .spacing(5)
                            .align_y(Alignment::Center),
                        )
                        .padding([3, 9])
                        .style(LauncherTheme::style_badge_green),
                        widget::text(msg)
                            .size(12)
                            .style(|t: &LauncherTheme| t.style_text(Color::Light))
                            .shaping(widget::text::Shaping::Advanced),
                        widget::horizontal_space(),
                        widget::button(
                            widget::text(tr(lang, "Restart Now", "إعادة التشغيل الآن"))
                                .size(12)
                                .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([5, 12])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(Message::UpdateRestartNow),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([8, 16])
                .width(Length::Fill)
                .style(LauncherTheme::style_card)
                .into()
            }
            LauncherUpdateState::Failed {
                tag,
                error,
                release_url,
            } => {
                let title = if lang == "ar" {
                    format!("تعذّر تنزيل التحديث ({tag})")
                } else {
                    format!("Couldn't download update ({tag})")
                };
                widget::container(
                    row![
                        icons::warn_s(15).style(|t: &LauncherTheme| widget::text::Style {
                            color: Some(t.accent_danger()),
                        }),
                        column![
                            widget::text(title)
                                .size(13)
                                .style(|t: &LauncherTheme| t.style_text(Color::White))
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(error)
                                .size(11)
                                .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                                .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        widget::button(
                            row![
                                icons::refresh_s(11),
                                widget::text(tr(lang, "Retry", "إعادة المحاولة"))
                                    .size(12)
                                    .shaping(widget::text::Shaping::Advanced),
                            ]
                            .spacing(5)
                            .align_y(Alignment::Center),
                        )
                        .padding([6, 12])
                        .style(LauncherTheme::style_button_primary)
                        .on_press(Message::UpdateRetry),
                        widget::button(
                            widget::text(tr(lang, "Open GitHub", "فتح GitHub"))
                                .size(12)
                                .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([6, 12])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(Message::CoreOpenLink(release_url.clone())),
                        widget::button(icons::close_s(11))
                            .padding([6, 8])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(Message::UpdateDismiss),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([10, 16])
                .width(Length::Fill)
                .style(LauncherTheme::style_card)
                .into()
            }
        };

        Some(
            widget::container(card)
                .padding([6, 12])
                .width(Length::Fill)
                .style(|t: &LauncherTheme| t.style_container_bg(0.0, Some(Color::ExtraDark)))
                .into(),
        )
    }

    #[cfg(not(feature = "auto_update"))]
    fn view_update_banner(&'_ self) -> Option<Element<'_>> {
        None
    }

    fn view_menu(&'_ self) -> Element<'_> {
        let menu = match &self.state {
            State::Launch(menu) => self.view_main_menu(menu),
            State::AccountLoginProgress(progress) => crate::menu_renderer::progress_card(
                tr(
                    self.config.c_language(),
                    "Logging into Microsoft Account",
                    "جارٍ تسجيل الدخول إلى حساب Microsoft",
                )
                .to_owned(),
                tr(
                    self.config.c_language(),
                    "Completing authentication and verifying your Minecraft profile...",
                    "جارٍ إكمال المصادقة والتحقق من ملف ماين كرافت الخاص بك...",
                ),
                vec![(String::new(), progress.view().into())],
                self.tick_timer,
                None,
            ),
            // `msg` is a dynamic message from elsewhere; shaping only, content unchanged.
            State::GenericMessage(msg) => {
                column![widget::text(msg).shaping(widget::text::Shaping::Advanced)]
                    .padding(16)
                    .into()
            }
            State::AccountLogin => view_account_login(self.config.c_language()),
            State::EditMods(menu) => {
                if let Some(inst) = self.selected_instance.as_ref() {
                    menu.view(inst, self.tick_timer, &self.images, self.window_state.size)
                } else {
                    widget::Space::new(Length::Fill, Length::Fill).into()
                }
            }
            State::Create(menu) => {
                let kind = if let MenuCreateInstance::Choosing(MenuCreateInstanceChoosing {
                    kind,
                    ..
                }) = menu
                {
                    *kind
                } else {
                    self.selected_instance
                        .as_ref()
                        .map_or(InstanceKind::Client, |n| n.kind)
                };
                menu.view(
                    self.instances.list_get(kind),
                    self.tick_timer,
                    self.config.c_language(),
                )
            }
            State::DuplicateInstance(menu) => menu.view(
                self.instances.list_get(menu.source.kind),
                self.config.sidebar.as_ref(),
                self.tick_timer,
            ),
            State::ConfirmAction {
                msg1,
                msg2,
                yes,
                no,
            } => view_confirm(msg1, msg2, yes, no, self.config.c_language()),
            State::Error { error } => view_error(error, self.config.c_language()),
            State::InstallFabric(menu) => {
                if let Some(inst) = self.selected_instance.as_ref() {
                    menu.view(inst, self.tick_timer)
                } else {
                    widget::Space::new(Length::Fill, Length::Fill).into()
                }
            }
            State::InstallJava => {
                let lang = self.config.c_language();
                let sections = self
                    .java_recv
                    .as_ref()
                    .map(|n| vec![(tr(lang, "Java Runtime", "بيئة Java").to_owned(), n.view().into())])
                    .unwrap_or_default();
                crate::menu_renderer::progress_card(
                    tr(lang, "Downloading Java", "جارٍ تنزيل Java").to_owned(),
                    tr(
                        lang,
                        "Installing the required Java runtime for this Minecraft version...",
                        "جارٍ تثبيت بيئة Java المطلوبة لإصدار ماين كرافت هذا...",
                    ),
                    sections,
                    self.tick_timer,
                    None,
                )
            }
            State::ModsDownload(menu) => {
                menu.view(&self.images, self.tick_timer, self.window_state.size.0)
            }
            State::ModsLibrary(menu) => {
                let folders = self
                    .config
                    .persistent
                    .as_ref()
                    .map(|p| p.mod_library_folders.as_slice())
                    .unwrap_or(&[]);
                menu.view(&self.images, folders, self.tick_timer)
            }
            State::ModDescription(menu) => menu.view(&self.images, self.tick_timer),
            State::LauncherSettings(menu) => {
                menu.view(&self.config, &self.discord_connection_state)
            }
            State::InstallPaper(menu) => menu.view(self.tick_timer),
            State::ChangeLog => view_changelog(&self.config),
            State::Welcome(menu) => menu.view(&self.config),
            State::EditJarMods(menu) => {
                if let Some(inst) = self.selected_instance.as_ref() {
                    menu.view(inst)
                } else {
                    widget::Space::new(Length::Fill, Length::Fill).into()
                }
            }
            State::ImportModpack(progress) => {
                let lang = self.config.c_language();
                crate::menu_renderer::progress_card(
                    tr(lang, "Installing Modpack", "جارٍ تثبيت حزمة المودات").to_owned(),
                    tr(
                        lang,
                        "Downloading mods and extracting overrides into your instance...",
                        "جارٍ تنزيل المودات واستخراج الملفات إلى نسختك...",
                    ),
                    vec![(
                        tr(lang, "Installation progress", "تقدم التثبيت").to_owned(),
                        progress.view().into(),
                    )],
                    self.tick_timer,
                    None,
                )
            }
            State::LogUploadResult { url } => view_log_upload_result(url, self.config.c_language()),
            State::CreateShortcut(menu) => menu.view(self.accounts.ui_dropdown()),
            State::LoginAlternate(menu) => menu.view(self.tick_timer, self.config.c_language()),
            State::ExportInstance(menu) => menu.view(self.tick_timer),

            State::LoginMS(menu) => menu.view(self.config.c_language()),
            State::CurseforgeManualDownload(menu) => menu.view(self.config.c_language()),
            State::License(menu) => menu.view(self.config.c_language()),
            State::ExportModsText(menu) => menu.view(),
            State::InstallForge(menu) => menu.view(self.tick_timer),
            #[cfg(feature = "auto_update")]
            State::UpdateFound(menu) => menu.view(self.config.c_language()),
            State::InstallOptifine(menu) => menu.view(self.tick_timer),
            State::ManagePresets(menu) => menu.view(self.tick_timer),
            State::RecommendedMods(menu) => menu.view(),
        };

        widget::mouse_area(if let State::Launch(_) = &self.state {
            menu
        } else {
            let round = !self.config.uses_system_decorations();
            widget::Column::new()
                .push_maybe({
                    let maximized = self.window_state.is_maximized;
                    let custom_decor = widget::mouse_area(
                        widget::container(self.view_window_decorations())
                            .height(32)
                            .width(Length::Fill)
                            .style(move |t: &LauncherTheme| {
                                t.style_container_bg_semiround(
                                    [!maximized, !maximized, false, false],
                                    Some((Color::ExtraDark, 1.0)),
                                )
                            }),
                    )
                    .on_press(Message::Window(WindowMessage::Dragged));
                    round.then_some(custom_decor)
                })
                .push(
                    widget::container(menu)
                        .style(move |t: &LauncherTheme| t.style_container_bg(0.0, None))
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .into()
        })
        .on_press(Message::CoreHideModal)
        .into()
    }

    fn view_window_decorations(&self) -> widget::Row<'_, Message, LauncherTheme> {
        const ICON_SIZE: u16 = 11;

        fn win_button(icon: widget::Text<'_, LauncherTheme>, m: Message) -> Element<'_> {
            row![
                widget::button(
                    row![icon.style(|t: &LauncherTheme| t.style_text(Color::Mid))]
                        .align_y(Alignment::Center)
                        .padding([4, 12]),
                )
                .padding(0)
                .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
                .on_press(m)
            ]
            .height(Length::Fill)
            .align_y(Alignment::Center)
            .padding([3.0, 1.5])
            .into()
        }

        let right = matches!(
            self.config
                .ui
                .as_ref()
                .map_or_default(|n| n.window_decorations),
            UiWindowDecorations::Right
        );

        let wcls_space = widget::mouse_area(column![].height(Length::Fill).width(6.5))
            .on_press(WindowMessage::ClickClose.into());
        let wcls = win_button(icons::close_s(ICON_SIZE), WindowMessage::ClickClose.into());
        let wmax = win_button(
            icons::maximize_s(ICON_SIZE),
            WindowMessage::ClickMaximize.into(),
        );
        let wmin = win_button(
            icons::minimize_s(ICON_SIZE),
            WindowMessage::ClickMinimize.into(),
        );
        if right {
            widget::Row::new()
                .push(widget::horizontal_space())
                .push(wmin)
                .push(wmax)
                .push(wcls)
                .push(wcls_space)
                .spacing(2)
        } else {
            widget::Row::new()
                .push(wcls_space)
                .push(wcls)
                .push(wmax)
                .push(wmin)
                .spacing(2)
        }
    }
}

// HOOK: Decorations
/*fn setup_window_borders(view: Element<'_>) -> Element<'_> {
    fn m(
        (w, h): (impl Into<Length>, impl Into<Length>),
        i: Interaction,
        d: Direction,
    ) -> widget::MouseArea<'static, Message, LauncherTheme> {
        widget::mouse_area(column![].width(w).height(h))
            .interaction(i)
            .on_press(WindowMessage::Resized(d).into())
    }

    widget::stack!(
        column![widget::container(view).padding(1)].padding(2),
        row![
            // Left
            widget::Column::new()
                .push(m(
                    (10, 10),
                    Interaction::ResizingDiagonallyDown,
                    Direction::NorthWest
                ))
                .push(m(
                    (10, Length::Fill),
                    Interaction::ResizingHorizontally,
                    Direction::West
                ))
                .push(m(
                    (10, 10),
                    Interaction::ResizingDiagonallyUp,
                    Direction::SouthWest
                )),
            column![
                m(
                    (Length::Fill, 10),
                    Interaction::ResizingVertically,
                    Direction::North
                ),
                widget::vertical_space(),
                m(
                    (Length::Fill, 10),
                    Interaction::ResizingVertically,
                    Direction::South
                )
            ],
            widget::Column::new()
                .push(m(
                    (10, 10),
                    Interaction::ResizingDiagonallyUp,
                    Direction::NorthEast
                ))
                .push(m(
                    (10, Length::Fill),
                    Interaction::ResizingHorizontally,
                    Direction::East
                ))
                .push(m(
                    (10, 10),
                    Interaction::ResizingDiagonallyDown,
                    Direction::SouthEast
                )),
        ]
    )
    .into()
}*/
