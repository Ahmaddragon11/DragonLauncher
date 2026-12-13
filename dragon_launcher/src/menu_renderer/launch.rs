use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};

use cfg_if::cfg_if;
use frostmark::MarkWidget;
use iced::widget::{column, horizontal_space, row, text_editor, tooltip::Position, vertical_space};
use iced::{Alignment, Length, widget};
use ql_core::{Instance, InstanceKind, LAUNCHER_VERSION_NAME};

use crate::config::sidebar::{SidebarNode, SidebarNodeKind};

use crate::cli::EXPERIMENTAL_MMC_IMPORT;
use crate::menu_renderer::onboarding::{IMG_LOGO, x86_warning_lang};
use crate::menu_renderer::{
    CTXI_SIZE, Column, FONT_MONO, barthin, ctx_button_icon, ctxbox, sidebar, tooltip_text,
    tsubtitle, view_info_message_lang,
};
use crate::state::{
    GameLogMessage, InstanceNotes, LaunchMessage, LaunchModal, LauncherSettingsTab,
    MainMenuMessage, NotesMessage, ShortcutMessage, SidebarMessage, SidebarScroll, WindowMessage,
};
use crate::{
    icons,
    state::{
        AccountMessage, CreateInstanceMessage, InstanceLog, LaunchTab, Launcher,
        LauncherSettingsMessage, ManageModsMessage, MenuLaunch, Message, State,
    },
    stylesheet::{color::Color, styles::LauncherTheme, widgets::StyleButton},
};

use super::{Element, button_with_icon, shortcut_ctrl, tooltip, tr};

// Glass icon pack (128px optimized copies in assets/packs/glass-icons-128/).
static GLASS_PLAY: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/01_play.png").as_slice(),
    )
});
static GLASS_MODS: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/03_mods.png").as_slice(),
    )
});
static GLASS_WORLDS: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/08_worlds.png").as_slice(),
    )
});
static GLASS_SETTINGS: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/09_settings.png").as_slice(),
    )
});
static GLASS_CONSOLE: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/12_console.png").as_slice(),
    )
});
static GLASS_FOLDER: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/16_folder.png").as_slice(),
    )
});
static GLASS_SCREENSHOTS: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(
        include_bytes!("../../../assets/packs/glass-icons-128/17_screenshots.png").as_slice(),
    )
});

fn glass_img(handle: &'static LazyLock<widget::image::Handle>, height: u16) -> Element<'static> {
    widget::image((*handle).clone()).height(height).into()
}

fn glass_button<'a>(
    handle: &'static LazyLock<widget::image::Handle>,
    label: &'a str,
    font_size: u16,
    icon_height: u16,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(
        row![
            glass_img(handle, icon_height + 4),
            widget::text(label)
                .size(font_size)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([9, 16])
}

fn tab_glass_icon(tab: LaunchTab) -> &'static LazyLock<widget::image::Handle> {
    match tab {
        LaunchTab::Buttons => &GLASS_PLAY,
        LaunchTab::Log => &GLASS_CONSOLE,
        LaunchTab::Edit => &GLASS_SETTINGS,
        LaunchTab::Files => &GLASS_FOLDER,
        LaunchTab::Screenshots => &GLASS_SCREENSHOTS,
        LaunchTab::Worlds => &GLASS_WORLDS,
    }
}

static INSTANCE_LOADER_CACHE: LazyLock<Mutex<HashMap<PathBuf, (Instant, String)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Reads and caches the instance's loader label (e.g. "Fabric Client", "Vanilla Client").
pub(crate) fn instance_loader_badge(instance: &Instance, lang: &str) -> String {
    const CACHE_TTL: Duration = Duration::from_secs(2);
    let config_path = instance.get_instance_path().join("config.json");
    let loader_name = if let Ok(cache) = INSTANCE_LOADER_CACHE.lock()
        && let Some((at, name)) = cache.get(&config_path)
        && at.elapsed() < CACHE_TTL
    {
        name.clone()
    } else {
        let parsed = std::fs::read_to_string(&config_path)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| {
                v.get("mod_type")
                    .and_then(|m| m.as_str())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "Vanilla".to_owned());
        if let Ok(mut cache) = INSTANCE_LOADER_CACHE.lock() {
            cache.insert(config_path, (Instant::now(), parsed.clone()));
        }
        parsed
    };

    let kind_label = match instance.kind {
        InstanceKind::Client => tr(lang, "Client", "عميل"),
        InstanceKind::Server => tr(lang, "Server", "سيرفر"),
    };
    if lang == "ar" {
        format!("{kind_label} {loader_name}")
    } else {
        format!("{loader_name} {kind_label}")
    }
}

pub(super) fn import_description(lang: &str) -> widget::Row<'static, Message, LauncherTheme> {
    row![
        icons::upload_s(11),
        column![
            widget::text(tr(lang, "Import Instance", "استيراد نسخة"))
                .size(13)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "(MultiMC/Prism/DragonLauncher...)",
                "(MultiMC/Prism/DragonLauncher...)",
            ))
            .size(10)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced)
        ]
    ]
    .align_y(Alignment::Center)
    .spacing(10)
}

impl Launcher {
    pub fn view_main_menu<'element>(
        &'element self,
        menu: &'element MenuLaunch,
    ) -> Element<'element> {
        let lang = self.config.c_language();
        let body: Element<'element> = if menu.sidebar_collapsed {
            let rail = widget::container(
                column![
                    tooltip_text(
                        widget::button(icons::new_s(15))
                            .padding([8, 10])
                            .style(LauncherTheme::style_button_primary)
                            .on_press(Message::CreateInstance(
                                CreateInstanceMessage::ScreenOpen(InstanceKind::Client),
                            )),
                        tr(lang, "New Instance", "نسخة جديدة"),
                        Position::Bottom,
                    ),
                    tooltip_text(
                        widget::button(icons::file_jar_s(15))
                            .padding([8, 10])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(Message::ModsLibrary(
                                crate::state::mods_library::ModsLibraryMessage::Open,
                            )),
                        tr(lang, "Global Mods Library", "مكتبة المودات الشاملة"),
                        Position::Bottom,
                    ),
                    vertical_space(),
                ]
                .spacing(8)
                .padding(8)
                .align_x(Alignment::Center),
            )
            .width(56)
            .height(Length::Fill)
            .style(|t: &LauncherTheme| t.style_container_bg(0.0, Some(Color::ExtraDark)));
            let content = widget::container(
                widget::mouse_area(self.get_tab(menu)).on_press(Message::CoreHideModal),
            )
            .width(Length::Fill)
            .height(Length::Fill);
            if menu.sidebar_rtl {
                row![content, rail]
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into()
            } else {
                row![rail, content]
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into()
            }
        } else {
            widget::pane_grid(&menu.sidebar_grid_state, |_, is_sidebar, _| {
                widget::mouse_area(if *is_sidebar {
                    self.get_sidebar(menu)
                } else {
                    self.get_tab(menu)
                })
                .on_press(Message::CoreHideModal)
                .into()
            })
            .on_resize(5, |t| SidebarMessage::Resize(t.ratio).into())
            .into()
        };
        widget::stack!(body)
            .push_maybe(Self::sidebar_context_menu(
                menu,
                self.config.c_language(),
                self.window_state.size,
                self.instance_clipboard.as_ref(),
                self.config.sidebar.as_ref().is_some_and(|s| s.has_any_folder()),
                self.config
                    .sidebar
                    .as_ref()
                    .is_some_and(|s| s.has_any_expanded_folder()),
            ))
            .push_maybe(self.sidebar_drag_tooltip(menu))
            .into()
    }

    fn get_tab<'a>(&'a self, menu: &'a MenuLaunch) -> Element<'a> {
        let decor = self.config.uses_system_decorations();
        let lang = self.config.c_language();
        let has_crashed = self
            .selected_instance
            .as_ref()
            .and_then(|sel| self.instances.logs_get(sel))
            .is_some_and(|log| log.has_crashed);

        let tab_body = if let Some(selected) = &self.selected_instance {
            match menu.tab {
                LaunchTab::Buttons => self.get_tab_main(menu, selected),
                LaunchTab::Log => self.get_tab_logs(menu, selected.kind).into(),
                LaunchTab::Screenshots => get_tab_screenshots(selected, lang),
                LaunchTab::Worlds => get_tab_worlds(selected, lang),
                LaunchTab::Files => get_tab_files(selected, lang),
                LaunchTab::Edit => {
                    if let Some(edit) = &menu.edit_instance {
                        edit.view(selected, self.custom_jar.as_ref())
                    } else {
                        widget::container(
                            column![
                                widget::text(tr(
                                    lang,
                                    "Error: This instance hadn't finished downloading, or files are missing\n(Couldn't read config.json)",
                                    "خطأ: لم ينتهِ تنزيل هذه النسخة، أو ملفات مفقودة\n(تعذّرت قراءة config.json)",
                                ))
                                .shaping(widget::text::Shaping::Advanced),
                                button_with_icon(
                                    icons::bin(),
                                    tr(lang, "Delete Instance", "حذف النسخة"),
                                    15,
                                )
                                .style(LauncherTheme::style_button_danger)
                                .on_press(Message::DeleteInstanceMenu)
                            ]
                            .spacing(12),
                        )
                        .padding(20)
                        .style(LauncherTheme::style_card)
                        .into()
                    }
                }
            }
        } else {
            let hero_empty = widget::container(
                column![
                    widget::image(IMG_LOGO.clone()).width(96),
                    row![
                        widget::text("DragonLauncher")
                            .size(24)
                            .style(|t: &LauncherTheme| t.style_text(Color::White)),
                        widget::container(
                            widget::text(format!("v{LAUNCHER_VERSION_NAME}"))
                                .size(12)
                                .font(FONT_MONO),
                        )
                        .padding([3, 9])
                        .style(LauncherTheme::style_badge),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    widget::text(if self.instances.list_has_no_instances() {
                        tr(
                            lang,
                            "Click \"New Instance\" to create your first Minecraft instance",
                            "اضغط «نسخة جديدة» لإنشاء أول نسخة ماين كرافت",
                        )
                    } else {
                        tr(
                            lang,
                            "Select an instance from the sidebar or below to get started",
                            "اختر نسخة من الشريط الجانبي أو من الأسفل للبدء",
                        )
                    })
                    .size(14)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                    widget::Space::with_height(4),
                    widget::button(
                        row![
                            icons::new_s(14),
                            widget::text(tr(lang, "New Instance", "نسخة جديدة"))
                                .size(15)
                                .shaping(widget::text::Shaping::Advanced)
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([10, 22])
                    .style(LauncherTheme::style_button_primary)
                    .on_press(Message::CreateInstance(CreateInstanceMessage::ScreenOpen(
                        InstanceKind::Client,
                    ))),
                ]
                .spacing(10)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .padding(24)
            .align_x(Alignment::Center)
            .style(LauncherTheme::style_card_accent);

            let cards = get_instance_cards(self);
            let has_cards = cards.is_some();
            column![hero_empty]
                .push_maybe(cfg!(target_arch = "x86").then(|| x86_warning_lang(lang)))
                .push_maybe(cards)
                .push_maybe((!has_cards).then(vertical_space))
                .push(get_footer_text(lang))
                .padding(16)
                .spacing(14)
                .into()
        };

        let mmc_import = EXPERIMENTAL_MMC_IMPORT.read().is_ok_and(|n| *n);

        widget::stack!(
            column![
                menu.get_tab_selector(
                    decor,
                    lang,
                    has_crashed,
                    self.selected_instance.as_ref(),
                ),
            ]
            .push_maybe(
                menu.message
                    .as_ref()
                    .map(|n| view_info_message_lang(n, MainMenuMessage::SetInfoMessage(None).into(), lang))
            )
            .push(
                widget::container(tab_body)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(14)
                    .style(|t: &LauncherTheme| t.style_container_bg(0.0, None)),
            )
        )
        .push_maybe(if let Some(LaunchModal::InstanceOptions) = &menu.modal {
            let popup = ctxbox(
                column![
                    ctx_button_icon(
                        icons::file_gear_s(CTXI_SIZE),
                        tr(lang, "Create Shortcut", "إنشاء اختصار"),
                    )
                    .on_press(Message::Multiple(vec![
                        ShortcutMessage::Open.into(),
                        MainMenuMessage::Modal(None).into(),
                    ])),
                    ctx_button_icon(
                        icons::upload_s(CTXI_SIZE),
                        tr(lang, "Export Instance", "تصدير النسخة"),
                    )
                    .on_press(Message::Multiple(vec![
                        Message::ExportInstanceOpen,
                        MainMenuMessage::Modal(None).into(),
                    ])),
                ]
                .push_maybe(mmc_import.then_some(widget::horizontal_rule(1).style(barthin)))
                .push_maybe(mmc_import.then(|| {
                    widget::button(import_description(lang))
                        .width(Length::Fill)
                        .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatDark))
                        .padding(4)
                        .on_press(CreateInstanceMessage::Import.into())
                }))
                .spacing(4),
            )
            .width(196);

            let aligned = row![horizontal_space(), popup];

            Some(
                column![widget::Space::with_height(155), aligned]
                    .padding([0, 24])
                    .width(Length::Fill),
            )
        } else {
            None
        })
        .push_maybe(
            if let Some(LaunchModal::CommandPalette(query)) = &menu.modal {
                Some(widget::center(get_command_palette(
                    query,
                    self.selected_instance.as_ref(),
                    lang,
                )))
            } else {
                None
            },
        )
        .into()
    }

    fn get_tab_main<'a>(&'a self, menu: &'a MenuLaunch, selected: &'a Instance) -> Element<'a> {
        let is_running = self.instances.is_running(selected);
        let lang = self.config.c_language();

        // Full-screen Markdown notes editor view
        if let Some(InstanceNotes::Editing { text_editor, .. }) = &menu.notes {
            return widget::container(
                column![
                    row![
                        icons::edit_s(18).style(|t: &LauncherTheme| widget::text::Style {
                            color: Some(t.accent_primary()),
                        }),
                        widget::text(tr(lang, "Editing Notes", "تعديل الملاحظات"))
                            .size(20)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                    widget::text(tr(
                        lang,
                        "Markdown is supported. Click Save when done — Cancel discards your changes.",
                        "Markdown مدعوم. اضغط حفظ عند الانتهاء — الإلغاء يتجاهل تغييراتك.",
                    ))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text_editor(text_editor)
                        .size(14)
                        .height(Length::Fill)
                        .on_action(|a| NotesMessage::Edit(a).into()),
                    row![
                        button_with_icon(icons::floppydisk_s(14), tr(lang, "Save", "حفظ"), 14)
                            .padding([8, 18])
                            .style(LauncherTheme::style_button_primary)
                            .on_press(NotesMessage::SaveEdit.into()),
                        button_with_icon(icons::close_s(14), tr(lang, "Cancel", "إلغاء"), 14)
                            .padding([8, 18])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(NotesMessage::CancelEdit.into()),
                    ]
                    .spacing(10)
                ]
                .spacing(12),
            )
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(LauncherTheme::style_card)
            .into();
        }

        // --- HERO CARD (Top) ---
        let header_icon: Element = instance_icon_id(selected)
            .and_then(|id| instance_icon_handle(&id))
            .or_else(|| instance_icon_handle(edition_icon_id(selected.kind)))
            .map(|handle| widget::image(handle).width(56).into())
            .unwrap_or_else(|| icons::file_jar_s(44).into());

        let icon_frame = widget::container(header_icon)
            .width(74)
            .height(74)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(|t: &LauncherTheme| widget::container::Style {
                background: Some(iced::Background::Color(
                    t.get(Color::ExtraDark).scale_alpha(0.85),
                )),
                border: iced::Border {
                    color: t.accent_primary().scale_alpha(0.45),
                    width: 1.25,
                    radius: 14.0.into(),
                },
                shadow: iced::Shadow {
                    color: t.accent_primary().scale_alpha(0.18),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 12.0,
                },
                ..Default::default()
            });

        let loader_badge = widget::container(
            widget::text(instance_loader_badge(selected, lang))
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([4, 10])
        .style(LauncherTheme::style_badge);

        let running_badge: Option<Element> = is_running.then(|| {
            widget::container(
                row![
                    icons::play_s(10),
                    widget::text(tr(lang, "Running", "قيد التشغيل"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([4, 10])
            .style(LauncherTheme::style_badge_green)
            .into()
        });

        let skin_preview: Option<Element> = {
            let skin = instance_skin_path(&selected.get_instance_path());
            crate::menu_renderer::cached_local_image(&skin, 128).map(|handle| {
                widget::container(widget::image(handle).height(56))
                    .padding(4)
                    .style(LauncherTheme::style_card_inner)
                    .into()
            })
        };

        let instance_identity = row![icon_frame]
            .push_maybe(skin_preview)
            .push(
                column![
                    widget::text(selected.get_name())
                        .size(26)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    row![loader_badge]
                        .push_maybe(running_badge)
                        .spacing(8)
                        .align_y(Alignment::Center),
                ]
                .spacing(6),
            )
            .spacing(14)
            .align_y(Alignment::Center);

        let main_buttons = row![
            if selected.is_server() {
                self.get_server_play_button(selected)
            } else {
                self.get_client_play_button(selected)
            },
            Self::get_mods_button(lang),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .wrap();

        // Clickable stats chips row
        let minecraft_dir = selected.get_dot_minecraft_path();
        let mods_count = files_list(&minecraft_dir.join("mods"))
            .iter()
            .filter(|entry| !entry.1)
            .count();
        let worlds_count = worlds_for(selected).len();
        let shots_count = screenshots_for(&minecraft_dir.join("screenshots")).len();

        let stat_chip = |handle: &'static LazyLock<widget::image::Handle>,
                         text_str: String,
                         msg: Message| {
            widget::button(
                row![
                    glass_img(handle, 18),
                    widget::text(text_str)
                        .size(13)
                        .style(|t: &LauncherTheme| t.style_text(Color::Light))
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([7, 14])
            .style(LauncherTheme::style_button_glass)
            .on_press(msg)
        };

        let mods_label = if lang == "ar" {
            crate::menu_renderer::ar_count(mods_count, "0 مود", "مود واحد", "مودان", "مودات", "مود")
        } else {
            format!("{mods_count} Mods")
        };
        let worlds_label = if lang == "ar" {
            crate::menu_renderer::ar_count(
                worlds_count,
                "0 عوالم",
                "عالم واحد",
                "عالمان",
                "عوالم",
                "عالم",
            )
        } else {
            format!("{worlds_count} Worlds")
        };
        let shots_label = if lang == "ar" {
            crate::menu_renderer::ar_count(
                shots_count,
                "0 لقطات",
                "لقطة واحدة",
                "لقطتان",
                "لقطات",
                "لقطة",
            )
        } else {
            format!("{shots_count} Screenshots")
        };

        let stats_row = row![
            stat_chip(&GLASS_MODS, mods_label, ManageModsMessage::Open.into()),
            stat_chip(
                &GLASS_WORLDS,
                worlds_label,
                MainMenuMessage::ChangeTab(LaunchTab::Worlds).into(),
            ),
            stat_chip(
                &GLASS_SCREENSHOTS,
                shots_label,
                MainMenuMessage::ChangeTab(LaunchTab::Screenshots).into(),
            ),
            horizontal_space(),
            tooltip_text(
                widget::button(icons::lines_s(13))
                    .padding([8, 12])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(MainMenuMessage::Modal(Some(LaunchModal::InstanceOptions)).into()),
                tr(lang, "Instance options", "خيارات النسخة"),
                Position::Top,
            ),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let hero_card = widget::container(
            column![
                row![instance_identity, horizontal_space(), main_buttons]
                    .spacing(16)
                    .align_y(Alignment::Center),
                stats_row,
            ]
            .push_maybe(
                self.library_recv
                    .as_ref()
                    .and_then(|n| n.message.as_deref())
                    .map(|msg| {
                        widget::text(msg)
                            .size(12)
                            .style(|t: &LauncherTheme| widget::text::Style {
                                color: Some(t.accent_primary()),
                            })
                            .shaping(widget::text::Shaping::Advanced)
                    }),
            )
            .spacing(14),
        )
        .width(Length::Fill)
        .padding(20)
        .style(LauncherTheme::style_card_accent);

        // --- LOWER SPLIT: LEFT NOTES CARD + RIGHT BRAND & STATUS CARD ---
        let notes_body: Element = match &menu.notes {
            None => widget::text(tr(
                lang,
                "No notes yet. Use \"Edit Notes\" below to add a note for this instance — Markdown is supported.",
                "لا ملاحظات بعد. استخدم «تعديل الملاحظات» بالأسفل لإضافة ملاحظة — Markdown مدعوم.",
            ))
            .size(13)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced)
            .into(),
            Some(InstanceNotes::Viewing { content, .. }) if content.trim().is_empty() => {
                widget::text(tr(
                    lang,
                    "No notes yet. Use \"Edit Notes\" below to add a note for this instance — Markdown is supported.",
                    "لا ملاحظات بعد. استخدم «تعديل الملاحظات» بالأسفل لإضافة ملاحظة — Markdown مدعوم.",
                ))
                .size(13)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced)
                .into()
            }
            Some(InstanceNotes::Viewing { mark_state, .. }) => widget::scrollable(
                column![MarkWidget::new(mark_state).heading_scale(0.75).text_size(14)]
                    .padding([2, 6]),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
            Some(InstanceNotes::Editing { .. }) => unreachable!(),
        };

        let notes_card = widget::container(
            column![
                row![
                    icons::file_s(15).style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_primary()),
                    }),
                    widget::text(tr(lang, "Notes", "الملاحظات"))
                        .size(16)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                widget::container(notes_body)
                    .width(Length::Fill)
                    .height(Length::Fill),
                widget::horizontal_rule(1).style(barthin),
                row![
                    widget::button(
                        row![
                            icons::edit_s(12).style(|t: &LauncherTheme| widget::text::Style {
                                color: Some(t.accent_primary()),
                            }),
                            widget::text(tr(lang, "Edit Notes", "تعديل الملاحظات"))
                                .size(13)
                                .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 14])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(NotesMessage::OpenEdit.into()),
                ],
            ]
            .spacing(12)
            .height(Length::Fill),
        )
        .width(Length::FillPortion(3))
        .height(Length::Fill)
        .padding(18)
        .style(LauncherTheme::style_card);

        // Right card: Original DragonLauncher Icon (IMG_LOGO) + Version + Dynamic Status
        let (status_label, status_is_running, status_is_launching) = if is_running {
            (
                tr(lang, "Status: Running", "الحالة: قيد التشغيل").to_owned(),
                true,
                false,
            )
        } else if self.is_launching_game {
            let dots = LauncherTheme::anim_wave_dots(self.tick_timer);
            (
                if lang == "ar" {
                    format!("الحالة: جارٍ التشغيل {dots}")
                } else {
                    format!("Status: Launching {dots}")
                },
                false,
                true,
            )
        } else {
            (
                tr(lang, "Status: Ready to Launch", "الحالة: جاهز للتشغيل").to_owned(),
                false,
                false,
            )
        };

        let status_pill = widget::container(
            widget::text(status_label)
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([5, 12])
        .style(move |t: &LauncherTheme| {
            if status_is_running {
                t.style_badge_green()
            } else if status_is_launching {
                t.style_badge_amber()
            } else {
                t.style_badge()
            }
        });

        let brand_card = widget::container(
            column![
                vertical_space(),
                // ORIGINAL DragonLauncher icon preserved untouched!
                widget::image(IMG_LOGO.clone()).width(88),
                widget::Space::with_height(4),
                row![
                    widget::text("DragonLauncher")
                        .size(18)
                        .style(|t: &LauncherTheme| t.style_text(Color::White)),
                    widget::text(format!("v{LAUNCHER_VERSION_NAME}"))
                        .size(14)
                        .font(FONT_MONO)
                        .style(|t: &LauncherTheme| widget::text::Style {
                            color: Some(t.accent_primary()),
                        }),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                widget::text(tr(lang, "by AHMADDRAGON", "بواسطة AHMADDRAGON"))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(8),
                status_pill,
                vertical_space(),
            ]
            .spacing(6)
            .align_x(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::FillPortion(2))
        .height(Length::Fill)
        .padding(18)
        .style(LauncherTheme::style_card);

        let lower_split = row![notes_card, brand_card]
            .spacing(14)
            .height(Length::Fill)
            .width(Length::Fill);

        column![hero_card, lower_split]
            .spacing(14)
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    }

    fn get_mods_button(lang: &str) -> widget::Button<'static, Message, LauncherTheme> {
        glass_button(&GLASS_MODS, tr(lang, "Mods", "المودات"), 14, 18)
            .padding([10, 16])
            .style(LauncherTheme::style_button_glass)
            .on_press(ManageModsMessage::Open.into())
    }

    fn get_tab_logs<'element>(
        &'element self,
        _menu: &'element MenuLaunch,
        kind: InstanceKind,
    ) -> widget::Column<'element, Message, LauncherTheme> {
        const TEXT_SIZE: f32 = 12.0;

        let lang = self.config.c_language();
        let State::Launch(menu) = &self.state else {
            return get_no_logs_message(lang);
        };
        let Some(log_state) = &menu.log_state else {
            return get_no_logs_message(lang);
        };

        let Some(InstanceLog {
            log: log_data,
            has_crashed,
            command,
        }) = self
            .selected_instance
            .as_ref()
            .and_then(|selection| self.instances.logs_get(selection))
        else {
            return get_no_logs_message(lang);
        };

        let log = widget::text_editor(&log_state.content)
            .font(FONT_MONO)
            .size(TEXT_SIZE)
            .height(Length::Fill)
            .on_action(|a| GameLogMessage::Action(a).into());

        let small_button = |i, t| {
            button_with_icon(i, t, 13)
                .padding([6, 12])
                .style(LauncherTheme::style_button_glass)
        };

        let upload_label = if menu.is_uploading_mclogs {
            tr(lang, "Uploading...", "جارٍ الرفع...")
        } else {
            tr(lang, "Share Logs (mclo.gs)", "مشاركة السجل (mclo.gs)")
        };

        let toolbar = widget::container(
            row![
                small_button(icons::file_s(12), tr(lang, "Copy Log", "نسخ السجل"))
                    .on_press(GameLogMessage::Copy.into()),
                small_button(icons::upload_s(12), upload_label).on_press_maybe(
                    (!log_data.is_empty() && !menu.is_uploading_mclogs)
                        .then_some(GameLogMessage::Upload.into())
                ),
                horizontal_space(),
                widget::text(tr(
                    lang,
                    "Having issues? Share your log for support.",
                    "تواجه مشكلة؟ شارك السجل للدعم.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                tooltip_text(
                    widget::button(icons::arrow_up_s(12))
                        .padding([5, 8])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(
                            GameLogMessage::Action(text_editor::Action::Move(
                                text_editor::Motion::PageUp
                            ))
                            .into()
                        ),
                    tr(lang, "Page Up", "صفحة لأعلى"),
                    Position::Bottom,
                ),
                tooltip_text(
                    widget::button(icons::arrow_down_s(12))
                        .padding([5, 8])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(Message::GameLog(GameLogMessage::Action(
                            text_editor::Action::Move(text_editor::Motion::PageDown)
                        ))),
                    tr(lang, "Page Down", "صفحة لأسفل"),
                    Position::Bottom,
                ),
                tooltip_text(
                    widget::button(
                        widget::text(tr(lang, "Bottom", "الأسفل"))
                            .size(11)
                            .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([5, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::GameLog(GameLogMessage::Action(
                        text_editor::Action::Move(text_editor::Motion::DocumentEnd)
                    ))),
                    tr(lang, "Jump to bottom of log", "الانتقال إلى نهاية السجل"),
                    Position::Bottom,
                ),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 14])
        .width(Length::Fill)
        .style(LauncherTheme::style_card);

        column![toolbar]
            .push_maybe(has_crashed.then_some({
                let hints = crash_hints(log_data, lang);
                let crash_actions = row![
                    small_button(icons::edit_s(12), tr(lang, "RAM & Settings", "الذاكرة والإعدادات"))
                        .on_press(MainMenuMessage::ChangeTab(LaunchTab::Edit).into()),
                    small_button(icons::download_s(12), tr(lang, "Manage Mods", "إدارة المودات"))
                        .on_press(ManageModsMessage::Open.into()),
                ]
                .spacing(8)
                .wrap();

                widget::container(
                    column![
                        widget::text(match kind {
                            InstanceKind::Client => {
                                tr(lang, "The game has crashed!", "تعطّلت اللعبة!")
                            }
                            InstanceKind::Server => {
                                tr(lang, "The server has crashed!", "تعطّل السيرفر!")
                            }
                        })
                        .size(16)
                        .style(|t: &LauncherTheme| widget::text::Style {
                            color: Some(t.accent_danger()),
                        })
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .push_maybe((!hints.is_empty()).then_some(
                        column![
                            widget::text(tr(lang, "Possible causes & fixes:", "أسباب محتملة وحلول:"))
                                .size(13)
                                .style(tsubtitle)
                                .shaping(widget::text::Shaping::Advanced),
                            widget::column(hints.iter().map(|hint| {
                                widget::text(format!("• {hint}"))
                                    .size(12)
                                    .style(|t: &LauncherTheme| t.style_text(Color::Light))
                                    .shaping(widget::text::Shaping::Advanced)
                                    .into()
                            }))
                            .spacing(3),
                        ]
                        .spacing(4),
                    ))
                    .push(crash_actions)
                    .spacing(8),
                )
                .padding(14)
                .width(Length::Fill)
                .style(|t: &LauncherTheme| widget::container::Style {
                    background: Some(iced::Background::Color(t.accent_danger().scale_alpha(0.12))),
                    border: iced::Border {
                        color: t.accent_danger().scale_alpha(0.5),
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    ..Default::default()
                })
            }))
            .push_maybe(matches!(kind, InstanceKind::Server).then_some(
                row![
                    widget::text_input(
                        tr(lang, "Enter server command...", "أدخل أمر السيرفر..."),
                        command
                    )
                    .on_input(Message::ServerCommandEdit)
                    .on_submit(Message::ServerCommandSubmit)
                    .padding([8, 12])
                    .width(Length::Fill),
                    widget::button(
                        widget::text(tr(lang, "Send", "إرسال"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([8, 16])
                    .style(LauncherTheme::style_button_primary)
                    .on_press(Message::ServerCommandSubmit),
                ]
                .spacing(8),
            ))
            .push(log)
            .spacing(10)
    }

    fn get_sidebar<'a>(&'a self, menu: &'a MenuLaunch) -> Element<'a> {
        let decor = self.config.uses_system_decorations();
        let lang = self.config.c_language();

        let search_query = if let Some(LaunchModal::SSearch(q)) = &menu.modal {
            Some(q.as_str())
        } else {
            None
        };
        let query_lower = search_query.unwrap_or("").trim().to_lowercase();

        let (list, match_count) = if let Some(sidebar) = &self.config.sidebar {
            let count = sidebar::count_matching_instances(&sidebar.list, &query_lower);
            let nodes = widget::column(
                sidebar
                    .list
                    .iter()
                    .filter(|node| sidebar::node_matches_search(node, &query_lower))
                    .map(|node| self.get_node_rendered(menu, node, sidebar::NodeMode::InTree(0))),
            )
            .spacing(4)
            .push(widget::Space::with_height(10));
            (nodes, count)
        } else {
            let dots = ".".repeat((self.tick_timer % 3) + 1);
            (
                column![
                    widget::text(format!("{}{dots}", tr(lang, "Loading", "جارٍ التحميل")))
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .padding(12),
                0,
            )
        };

        let list_section = column![
            widget::mouse_area(
                widget::scrollable(list)
                    .height(Length::Fill)
                    .style(LauncherTheme::style_scrollable_flat_extra_dark)
                    .id(widget::scrollable::Id::new("MenuLaunch:sidebar"))
                    .on_scroll(|n| {
                        let remaining = n.content_bounds().height - n.bounds().height;
                        SidebarMessage::Scroll(SidebarScroll {
                            remaining,
                            offset: n.absolute_offset().y,
                            bounds: Some(n.bounds()),
                        })
                        .into()
                    })
            )
            .on_right_press(
                MainMenuMessage::Modal(Some(LaunchModal::SCtxMenu(
                    None,
                    self.window_state.mouse_pos
                )))
                .into()
            )
            .on_press(SidebarMessage::DragDrop(None).into()),
            widget::container(self.get_accounts_bar())
                .padding([8, 10])
                .width(Length::Fill),
        ]
        .spacing(4)
        .width(Length::Fill);

        let search_box = search_query.map(|search| {
            let count_text = if lang == "ar" {
                format!("{match_count} نتائج مطابقة")
            } else if match_count == 1 {
                "1 result found".to_owned()
            } else {
                format!("{match_count} results found")
            };
            column![
                search_input(search, lang),
                widget::text(count_text)
                    .size(11)
                    .style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_primary()),
                    })
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .padding([0, 10])
            .spacing(4)
        });

        let brand_header = widget::container(
            row![
                widget::image(IMG_LOGO.clone()).width(24),
                widget::text("DragonLauncher")
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding(iced::Padding {
            top: 12.0,
            right: 12.0,
            bottom: 4.0,
            left: 12.0,
        })
        .width(Length::Fill);

        let mods_lib_btn = tooltip_text(
            widget::button(
                row![icons::file_jar_s(13)]
                    .align_y(Alignment::Center)
                    .spacing(4),
            )
            .padding([7, 10])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::ModsLibrary(
                crate::state::mods_library::ModsLibraryMessage::Open,
            )),
            tr(lang, "Global Mods Library", "مكتبة المودات الشاملة"),
            Position::Bottom,
        );

        let top_controls = column![
            get_sidebar_new_button(lang),
            row![
                get_sidebar_search_button(search_query.is_some(), lang),
                get_sidebar_new_folder_button(lang),
                mods_lib_btn,
            ]
            .spacing(6)
            .width(Length::Fill),
        ]
        .spacing(8)
        .padding([8, 10]);

        let has_folders = self
            .config
            .sidebar
            .as_ref()
            .is_some_and(|s| s.has_any_folder());
        let any_expanded = self
            .config
            .sidebar
            .as_ref()
            .is_some_and(|s| s.has_any_expanded_folder());

        let section_header = widget::container(
            row![
                widget::text(tr(lang, "INSTANCES", "النسخ"))
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::container(
                    widget::text(match_count.to_string())
                        .size(10)
                        .font(FONT_MONO)
                )
                .padding([1, 6])
                .style(LauncherTheme::style_badge),
                horizontal_space(),
            ]
            .push_maybe(self.instance_clipboard.as_ref().map(|copied| {
                let tip = if lang == "ar" {
                    format!("لصق «{}»", copied.get_name())
                } else {
                    format!("Paste \"{}\"", copied.get_name())
                };
                tooltip(
                    widget::button(
                        row![
                            icons::floppydisk_s(10),
                            widget::text(tr(lang, "Paste", "لصق"))
                                .size(10)
                                .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .padding([3, 7])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(SidebarMessage::PasteInstance(None).into()),
                    widget::text(tip)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                    Position::Top,
                )
            }))
            .push_maybe(has_folders.then(|| {
                let target_expanded = !any_expanded;
                let tip = if target_expanded {
                    tr(lang, "Expand all folders", "فتح كل المجلدات")
                } else {
                    tr(lang, "Collapse all folders", "طي كل المجلدات")
                };
                tooltip(
                    widget::button(if target_expanded {
                        icons::arrow_down_s(10)
                    } else {
                        icons::arrow_up_s(10)
                    })
                    .padding([3, 6])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(SidebarMessage::SetAllExpanded(target_expanded).into()),
                    widget::text(tip)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                    Position::Top,
                )
            }))
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([4, 12]);

        widget::container(
            column![
                brand_header,
                top_controls,
            ]
            .push_maybe(search_box)
            .push(section_header)
            .push(list_section)
            .spacing(4),
        )
        .height(Length::Fill)
        .style(move |t: &LauncherTheme| {
            let rtl = self.config.c_language() == "ar";
            t.style_container_bg_semiround(
                if rtl {
                    [false, !decor, false, false]
                } else {
                    [!decor, false, false, false]
                },
                Some((Color::ExtraDark, 0.96)),
            )
        })
        .into()
    }

    pub(super) fn get_running_icon(
        &self,
        name: &str,
        kind: InstanceKind,
    ) -> Option<widget::Row<'static, Message, LauncherTheme>> {
        if self.instances.is_running(&Instance::new(name, kind)) {
            Some(row![
                horizontal_space(),
                icons::play_s(11).style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_green()),
                }),
                widget::Space::with_width(14),
            ])
        } else {
            None
        }
    }

    fn get_accounts_bar(&self) -> Element<'_> {
        let dropdown: Element = widget::pick_list(
            self.accounts.ui_dropdown(),
            Some(&self.accounts.selected),
            |n| AccountMessage::Selected(n).into(),
        )
        .padding([6, 10])
        .width(Length::Fill)
        .into();

        let lang = self.config.c_language();
        let is_offline = self.accounts.has_selected_offline();

        let status_badge = widget::container(
            widget::text(if is_offline {
                tr(lang, "Offline", "محلي")
            } else {
                tr(lang, "Online", "متصل")
            })
            .size(10)
            .shaping(widget::text::Shaping::Advanced),
        )
        .padding([2, 7])
        .style(move |t: &LauncherTheme| {
            if is_offline {
                t.style_badge_amber()
            } else {
                t.style_badge_green()
            }
        });

        let header = row![
            widget::text(tr(lang, "Accounts", "الحسابات"))
                .size(13)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            status_badge,
            horizontal_space(),
        ]
        .push_maybe((!is_offline).then_some(
            widget::button(
                widget::text(tr(lang, "Logout", "خروج"))
                    .size(11)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([2, 8])
            .style(LauncherTheme::style_button_glass)
            .on_press(AccountMessage::LogoutCheck.into()),
        ))
        .spacing(6)
        .align_y(Alignment::Center);

        widget::container(
            column![header, dropdown]
                .push_maybe(is_offline.then_some(
                    widget::text_input(
                        tr(lang, "Enter username...", "أدخل اسم المستخدم..."),
                        &self.config.username,
                    )
                    .padding([7, 10])
                    .size(13)
                    .on_input(|t| MainMenuMessage::UsernameSet(t).into())
                    .width(Length::Fill),
                ))
                .spacing(8),
        )
        .padding(12)
        .width(Length::Fill)
        .style(LauncherTheme::style_card_accent)
        .into()
    }

    fn get_client_play_button(
        &'_ self,
        selected: &Instance,
    ) -> widget::Tooltip<'_, Message, LauncherTheme> {
        let lang = self.config.c_language();
        let anim_phase = LauncherTheme::pulse_wave(self.tick_timer);
        let play_button = glass_button(&GLASS_PLAY, tr(lang, "Play", "العب"), 16, 20)
            .padding([10, 22])
            .style(LauncherTheme::style_button_primary)
            .width(136);
        let is_offline = self.accounts.has_selected_offline();

        if self.config.username.is_empty() && is_offline {
            tooltip_text(
                play_button,
                tr(lang, "Username is empty!", "اسم المستخدم فارغ!"),
                Position::Bottom,
            )
        } else if self.config.username.contains(' ') && is_offline {
            tooltip_text(
                play_button,
                tr(
                    lang,
                    "Username contains spaces!",
                    "اسم المستخدم يحتوي على مسافات!",
                ),
                Position::Bottom,
            )
        } else if self.instances.is_running(selected) {
            tooltip(
                button_with_icon(icons::close_s(14), tr(lang, "Kill", "إيقاف"), 16)
                    .padding([10, 22])
                    .style(LauncherTheme::style_button_danger)
                    .on_press(LaunchMessage::Kill.into())
                    .width(136),
                shortcut_ctrl("Backspace"),
                Position::Bottom,
            )
        } else if self.is_launching_game {
            let dots = LauncherTheme::anim_wave_dots(self.tick_timer);
            tooltip_text(
                glass_button(&GLASS_PLAY, dots, 14, 20)
                    .padding([10, 18])
                    .style(move |t: &LauncherTheme, s| t.style_button_primary_pulse(s, anim_phase))
                    .width(136),
                tr(lang, "Launching game...", "جارٍ تشغيل اللعبة..."),
                Position::Bottom,
            )
        } else {
            tooltip(
                play_button.on_press(LaunchMessage::Start.into()),
                shortcut_ctrl("Enter"),
                Position::Bottom,
            )
        }
    }

    fn get_server_play_button(
        &self,
        selected: &Instance,
    ) -> widget::Tooltip<'_, Message, LauncherTheme> {
        let lang = self.config.c_language();
        let anim_phase = LauncherTheme::pulse_wave(self.tick_timer);
        if self.instances.is_running(selected) {
            tooltip(
                button_with_icon(icons::close_s(14), tr(lang, "Stop", "إيقاف"), 16)
                    .padding([10, 22])
                    .style(LauncherTheme::style_button_danger)
                    .width(136)
                    .on_press(LaunchMessage::Kill.into()),
                shortcut_ctrl("Backspace"),
                Position::Bottom,
            )
        } else if self.is_launching_game {
            let dots = LauncherTheme::anim_wave_dots(self.tick_timer);
            tooltip_text(
                glass_button(&GLASS_PLAY, dots, 14, 20)
                    .padding([10, 18])
                    .style(move |t: &LauncherTheme, s| t.style_button_primary_pulse(s, anim_phase))
                    .width(136),
                tr(lang, "Starting server...", "جارٍ تشغيل السيرفر..."),
                Position::Bottom,
            )
        } else {
            tooltip_text(
                glass_button(&GLASS_PLAY, tr(lang, "Start", "تشغيل"), 16, 20)
                    .padding([10, 22])
                    .style(LauncherTheme::style_button_primary)
                    .width(136)
                    .on_press(LaunchMessage::Start.into()),
                tr(
                    lang,
                    "By starting the server, you agree to the EULA",
                    "بتشغيل السيرفر، فإنك توافق على اتفاقية EULA",
                ),
                Position::Bottom,
            )
        }
    }
}

fn search_input<'a>(search: &'a str, lang: &'a str) -> widget::Stack<'a, Message, LauncherTheme> {
    let is_ar = lang == "ar";
    widget::stack!(
        widget::text_input(tr(lang, "Search instances...", "ابحث في النسخ..."), search)
            .on_input(|s| MainMenuMessage::Modal(Some(LaunchModal::SSearch(s))).into())
            .size(13)
            .padding([6, 10]),
        column![
            widget::Row::new()
                .push_maybe((!search.is_empty()).then(|| {
                    widget::button(icons::close_s(10))
                        .padding([4, 7])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(
                            MainMenuMessage::Modal(Some(LaunchModal::SSearch(String::new())))
                                .into(),
                        )
                }))
                .align_y(Alignment::Center)
                .height(Length::Fill)
        ]
        .padding(3)
        .width(Length::Fill)
        .align_x(if is_ar {
            Alignment::Start
        } else {
            Alignment::End
        })
    )
}

fn get_sidebar_new_folder_button(lang: &str) -> widget::Tooltip<'static, Message, LauncherTheme> {
    tooltip_text(
        widget::button(
            widget::container(icons::folder_s(14))
                .width(Length::Fill)
                .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 6])
        .style(LauncherTheme::style_button_glass)
        .on_press(SidebarMessage::NewFolder(None).into()),
        tr(lang, "New folder", "مجلد جديد"),
        Position::Bottom,
    )
}

fn get_sidebar_search_button(
    is_searching: bool,
    lang: &str,
) -> widget::Tooltip<'static, Message, LauncherTheme> {
    tooltip_text(
        widget::button(
            widget::container(icons::search_s(14))
                .width(Length::Fill)
                .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 6])
        .style(move |t: &LauncherTheme, status| t.style_button_pill(status, is_searching))
        .on_press(if is_searching {
            MainMenuMessage::Modal(None).into()
        } else {
            Message::Multiple(vec![
                MainMenuMessage::Modal(Some(LaunchModal::SSearch(String::new()))).into(),
                Message::CoreFocusNext,
            ])
        }),
        if is_searching {
            tr(lang, "Close search", "إغلاق البحث")
        } else {
            tr(lang, "Search instances", "البحث في النسخ")
        },
        Position::Bottom,
    )
}

impl MenuLaunch {
    fn get_tab_selector<'a>(
        &'a self,
        decor: bool,
        lang: &'a str,
        has_crashed: bool,
        selected: Option<&'a Instance>,
    ) -> Element<'a> {
        let sidebar_toggle = tooltip_text(
            widget::button(icons::lines_s(13))
                .padding([7, 10])
                .style(LauncherTheme::style_button_glass)
                .on_press(MainMenuMessage::ToggleSidebar.into()),
            if self.sidebar_collapsed {
                tr(lang, "Expand sidebar", "توسيع الشريط الجانبي")
            } else {
                tr(lang, "Collapse sidebar", "طي الشريط الجانبي")
            },
            Position::Bottom,
        );

        let tabs_row = widget::row(
            [
                LaunchTab::Buttons,
                LaunchTab::Edit,
                LaunchTab::Log,
                LaunchTab::Files,
                LaunchTab::Screenshots,
                LaunchTab::Worlds,
            ]
            .into_iter()
            .map(|n| render_tab_button(n, self, lang, has_crashed)),
        )
        .spacing(6)
        .align_y(Alignment::Center)
        .wrap();

        let quick_actions = row![
            tooltip_text(
                widget::button(icons::search_s(13))
                    .padding([7, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(
                        MainMenuMessage::Modal(Some(LaunchModal::CommandPalette(String::new())))
                            .into()
                    ),
                tr(lang, "Command Palette (Ctrl+K)", "لوحة الأوامر (Ctrl+K)"),
                Position::Bottom,
            ),
            tooltip_text(
                widget::button(icons::file_jar_s(13))
                    .padding([7, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::ModsLibrary(
                        crate::state::mods_library::ModsLibraryMessage::Open,
                    )),
                tr(lang, "Global Mods Library", "مكتبة المودات الشاملة"),
                Position::Bottom,
            ),
        ]
        .push_maybe(selected.map(|inst| {
            let path = inst.get_dot_minecraft_path();
            tooltip_text(
                widget::button(icons::folder_s(13))
                    .padding([7, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::CoreOpenPath(path)),
                tr(lang, "Open instance folder", "فتح مجلد النسخة"),
                Position::Bottom,
            )
        }))
        .push(tooltip_text(
            widget::button(icons::gear_s(13))
                .padding([7, 10])
                .style(LauncherTheme::style_button_glass)
                .on_press(LauncherSettingsMessage::Open(LauncherSettingsTab::default()).into()),
            tr(lang, "Settings", "الإعدادات"),
            Position::Bottom,
        ))
        .spacing(6)
        .align_y(Alignment::Center);

        let rtl = self.sidebar_rtl;
        let bar_row = if rtl {
            row![
                quick_actions,
                widget::container(tabs_row)
                    .width(Length::Fill)
                    .align_x(Alignment::End),
                sidebar_toggle,
            ]
        } else {
            row![
                sidebar_toggle,
                widget::container(tabs_row).width(Length::Fill),
                quick_actions,
            ]
        }
        .spacing(8)
        .padding([8, 12])
        .width(Length::Fill)
        .align_y(Alignment::Center);

        widget::mouse_area(
            widget::container(bar_row)
                .width(Length::Fill)
                .style(move |n: &LauncherTheme| {
                    n.style_container_bg_semiround(
                        if rtl {
                            [!decor, false, false, false]
                        } else {
                            [false, !decor, false, false]
                        },
                        Some((Color::ExtraDark, 0.96)),
                    )
                }),
        )
        .on_press(WindowMessage::Dragged.into())
        .into()
    }
}

fn render_tab_button<'a>(
    tab: LaunchTab,
    menu: &'a MenuLaunch,
    lang: &str,
    has_crashed: bool,
) -> Element<'a> {
    let is_active = menu.tab == tab;
    let is_warn = matches!(tab, LaunchTab::Log) && has_crashed;

    let txt = widget::text(tab.label(lang))
        .shaping(widget::text::Shaping::Advanced)
        .size(13);

    widget::button(
        row![glass_img(tab_glass_icon(tab), 17), txt]
            .spacing(6)
            .align_y(Alignment::Center),
    )
    .style(move |n: &LauncherTheme, status| n.style_button_tab(status, is_active, is_warn))
    .on_press_maybe((!is_active).then_some(MainMenuMessage::ChangeTab(tab).into()))
    .padding([7, 12])
    .into()
}

/// Ready-made per-instance icons: bundled edition icons + 32 isometric 3D Minecraft blocks.
pub(crate) const INSTANCE_ICON_CHOICES: &[(&str, &str)] = &[
    ("edition_java", "Java Edition"),
    ("edition_vanilla", "Vanilla Release"),
    ("edition_modded", "Modded (Fabric/Forge)"),
    ("edition_modpack", "Modpack"),
    ("edition_server", "Server"),
    ("edition_survival", "Survival World"),
    ("edition_performance", "Performance"),
    ("grass", "Grass Block"),
    ("dirt", "Dirt"),
    ("stone", "Stone"),
    ("cobblestone", "Cobblestone"),
    ("oak_log", "Oak Log"),
    ("crafting", "Crafting Table"),
    ("furnace", "Furnace"),
    ("chest", "Chest"),
    ("bookshelf", "Bookshelf"),
    ("enchanting_table", "Enchanting Table"),
    ("beacon", "Beacon"),
    ("tnt", "TNT"),
    ("diamond_ore", "Diamond Ore"),
    ("diamond_block", "Diamond Block"),
    ("emerald_block", "Emerald Block"),
    ("gold_block", "Gold Block"),
    ("iron_block", "Iron Block"),
    ("netherite_block", "Netherite Block"),
    ("redstone_ore", "Redstone Ore"),
    ("lapis_block", "Lapis Block"),
    ("obsidian", "Obsidian"),
    ("crying_obsidian", "Crying Obsidian"),
    ("glowstone", "Glowstone"),
    ("magma", "Magma Block"),
    ("amethyst", "Amethyst"),
    ("ice", "Packed Ice"),
    ("slime", "Slime Block"),
    ("honey", "Honey Block"),
    ("sculk", "Sculk"),
    ("end_stone", "End Stone"),
    ("creeper", "Creeper"),
    ("pumpkin", "Pumpkin"),
];

static INSTANCE_ICON_CACHE: LazyLock<Mutex<HashMap<PathBuf, Option<String>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn instance_icon_path(instance_dir: &Path) -> PathBuf {
    instance_dir.join(".dragon_icon.txt")
}

pub(crate) fn instance_skin_path(instance_dir: &Path) -> PathBuf {
    instance_dir.join(".dragon").join("skin.png")
}

pub(crate) fn instance_icon_id(instance: &Instance) -> Option<String> {
    let instance_dir = instance.get_instance_path();
    if let Ok(cache) = INSTANCE_ICON_CACHE.lock()
        && let Some(id) = cache.get(&instance_dir)
    {
        return id.clone();
    }
    let id = std::fs::read_to_string(instance_icon_path(&instance_dir))
        .ok()
        .and_then(|text| {
            let id = text.trim().to_owned();
            (!id.is_empty()).then_some(id)
        });
    if let Ok(mut cache) = INSTANCE_ICON_CACHE.lock() {
        cache.insert(instance_dir, id.clone());
    }
    id
}

pub(crate) fn set_instance_icon(instance_dir: PathBuf, id: Option<String>) {
    match &id {
        Some(id) => {
            let _ = std::fs::create_dir_all(&instance_dir);
            let _ = std::fs::write(instance_icon_path(&instance_dir), id);
        }
        None => {
            let _ = std::fs::remove_file(instance_icon_path(&instance_dir));
        }
    }
    if let Ok(mut cache) = INSTANCE_ICON_CACHE.lock() {
        cache.insert(instance_dir, id);
    }
}

/// Default edition icon for instances without a custom icon: servers get
/// the multiplayer icon, clients the Java Edition icon.
pub(crate) fn edition_icon_id(kind: InstanceKind) -> &'static str {
    match kind {
        InstanceKind::Server => "edition_server",
        InstanceKind::Client => "edition_java",
    }
}

static INSTANCE_ICON_HANDLES: LazyLock<HashMap<&'static str, widget::image::Handle>> =
    LazyLock::new(|| {
        let entries: &[(&'static str, &'static [u8])] = &[
            (
                "edition_java",
                include_bytes!("../../../assets/packs/glass-icons-128/11_java.png").as_slice(),
            ),
            (
                "edition_vanilla",
                include_bytes!("../../../assets/packs/glass-icons-128/02_versions.png").as_slice(),
            ),
            (
                "edition_modded",
                include_bytes!("../../../assets/packs/glass-icons-128/03_mods.png").as_slice(),
            ),
            (
                "edition_modpack",
                include_bytes!("../../../assets/packs/glass-icons-128/04_modpacks.png").as_slice(),
            ),
            (
                "edition_server",
                include_bytes!("../../../assets/packs/glass-icons-128/13_multiplayer.png").as_slice(),
            ),
            (
                "edition_survival",
                include_bytes!("../../../assets/packs/glass-icons-128/08_worlds.png").as_slice(),
            ),
            (
                "edition_performance",
                include_bytes!("../../../assets/packs/glass-icons-128/20_fps_boost.png").as_slice(),
            ),
            (
                "grass",
                include_bytes!("../../../assets/instance_icons/grass.png").as_slice(),
            ),
            (
                "dirt",
                include_bytes!("../../../assets/instance_icons/dirt.png").as_slice(),
            ),
            (
                "stone",
                include_bytes!("../../../assets/instance_icons/stone.png").as_slice(),
            ),
            (
                "cobblestone",
                include_bytes!("../../../assets/instance_icons/cobblestone.png").as_slice(),
            ),
            (
                "oak_log",
                include_bytes!("../../../assets/instance_icons/oak_log.png").as_slice(),
            ),
            (
                "crafting",
                include_bytes!("../../../assets/instance_icons/crafting.png").as_slice(),
            ),
            (
                "furnace",
                include_bytes!("../../../assets/instance_icons/furnace.png").as_slice(),
            ),
            (
                "chest",
                include_bytes!("../../../assets/instance_icons/chest.png").as_slice(),
            ),
            (
                "bookshelf",
                include_bytes!("../../../assets/instance_icons/bookshelf.png").as_slice(),
            ),
            (
                "enchanting_table",
                include_bytes!("../../../assets/instance_icons/enchanting_table.png").as_slice(),
            ),
            (
                "beacon",
                include_bytes!("../../../assets/instance_icons/beacon.png").as_slice(),
            ),
            (
                "tnt",
                include_bytes!("../../../assets/instance_icons/tnt.png").as_slice(),
            ),
            (
                "diamond_ore",
                include_bytes!("../../../assets/instance_icons/diamond_ore.png").as_slice(),
            ),
            (
                "diamond_block",
                include_bytes!("../../../assets/instance_icons/diamond_block.png").as_slice(),
            ),
            (
                "emerald_block",
                include_bytes!("../../../assets/instance_icons/emerald_block.png").as_slice(),
            ),
            (
                "gold_block",
                include_bytes!("../../../assets/instance_icons/gold_block.png").as_slice(),
            ),
            (
                "iron_block",
                include_bytes!("../../../assets/instance_icons/iron_block.png").as_slice(),
            ),
            (
                "netherite_block",
                include_bytes!("../../../assets/instance_icons/netherite_block.png").as_slice(),
            ),
            (
                "redstone_ore",
                include_bytes!("../../../assets/instance_icons/redstone_ore.png").as_slice(),
            ),
            (
                "lapis_block",
                include_bytes!("../../../assets/instance_icons/lapis_block.png").as_slice(),
            ),
            (
                "obsidian",
                include_bytes!("../../../assets/instance_icons/obsidian.png").as_slice(),
            ),
            (
                "crying_obsidian",
                include_bytes!("../../../assets/instance_icons/crying_obsidian.png").as_slice(),
            ),
            (
                "glowstone",
                include_bytes!("../../../assets/instance_icons/glowstone.png").as_slice(),
            ),
            (
                "magma",
                include_bytes!("../../../assets/instance_icons/magma.png").as_slice(),
            ),
            (
                "amethyst",
                include_bytes!("../../../assets/instance_icons/amethyst.png").as_slice(),
            ),
            (
                "ice",
                include_bytes!("../../../assets/instance_icons/ice.png").as_slice(),
            ),
            (
                "slime",
                include_bytes!("../../../assets/instance_icons/slime.png").as_slice(),
            ),
            (
                "honey",
                include_bytes!("../../../assets/instance_icons/honey.png").as_slice(),
            ),
            (
                "sculk",
                include_bytes!("../../../assets/instance_icons/sculk.png").as_slice(),
            ),
            (
                "end_stone",
                include_bytes!("../../../assets/instance_icons/end_stone.png").as_slice(),
            ),
            (
                "creeper",
                include_bytes!("../../../assets/instance_icons/creeper.png").as_slice(),
            ),
            (
                "pumpkin",
                include_bytes!("../../../assets/instance_icons/pumpkin.png").as_slice(),
            ),
        ];
        entries
            .iter()
            .map(|(id, bytes)| (*id, widget::image::Handle::from_bytes(*bytes)))
            .collect()
    });

pub(crate) fn instance_icon_handle(id: &str) -> Option<widget::image::Handle> {
    INSTANCE_ICON_HANDLES.get(id).cloned()
}

#[derive(Clone)]
struct WorldEntry {
    path: PathBuf,
    name: String,
    icon: Option<PathBuf>,
    modified: SystemTime,
}

static WORLDS_CACHE: LazyLock<Mutex<HashMap<PathBuf, (Instant, Vec<WorldEntry>)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn worlds_for(selected: &Instance) -> Vec<WorldEntry> {
    const CACHE_TTL: Duration = Duration::from_secs(2);
    let minecraft_dir = selected.get_dot_minecraft_path();
    let search_dir = if selected.is_server() {
        minecraft_dir.clone()
    } else {
        minecraft_dir.join("saves")
    };
    if let Ok(cache) = WORLDS_CACHE.lock()
        && let Some((at, worlds)) = cache.get(&search_dir)
        && at.elapsed() < CACHE_TTL
    {
        return worlds.clone();
    }

    let mut worlds: Vec<WorldEntry> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(&search_dir) {
        for entry in read_dir.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let path = entry.path();
            if selected.is_server() && !path.join("level.dat").exists() {
                continue;
            }
            let icon = path.join("icon.png");
            let modified = path
                .join("level.dat")
                .metadata()
                .and_then(|m| m.modified())
                .or_else(|_| entry.metadata().and_then(|m| m.modified()))
                .unwrap_or(SystemTime::UNIX_EPOCH);
            worlds.push(WorldEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                icon: icon.exists().then_some(icon),
                path,
                modified,
            });
        }
    }
    worlds.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.name.cmp(&b.name))
    });

    if let Ok(mut cache) = WORLDS_CACHE.lock() {
        cache.insert(search_dir, (Instant::now(), worlds.clone()));
    }
    worlds
}

fn format_datetime(time: SystemTime) -> String {
    chrono::DateTime::<chrono::Local>::from(time)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

fn format_file_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}

fn get_tab_worlds<'a>(selected: &'a Instance, lang: &'a str) -> Element<'a> {
    let minecraft_dir = selected.get_dot_minecraft_path();
    let saves_dir = if selected.is_server() {
        minecraft_dir.clone()
    } else {
        minecraft_dir.join("saves")
    };
    let worlds = worlds_for(selected);

    let header = widget::container(
        row![
            glass_img(&GLASS_WORLDS, 24),
            widget::text(tr(lang, "Worlds", "العوالم"))
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::container(
                widget::text(format!("{} {}", worlds.len(), tr(lang, "found", "موجود")))
                    .size(11)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([3, 9])
            .style(LauncherTheme::style_badge),
            horizontal_space(),
            button_with_icon(
                icons::folder_s(13),
                tr(lang, "Open Saves Folder", "فتح مجلد الحفظ"),
                13,
            )
            .padding([7, 14])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::CoreOpenPath(saves_dir.clone())),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([12, 16])
    .width(Length::Fill)
    .style(LauncherTheme::style_card);

    if worlds.is_empty() {
        return column![
            header,
            widget::container(
                column![
                    widget::image(IMG_LOGO.clone()).width(88),
                    widget::text(tr(lang, "No worlds yet.", "لا عوالم بعد."))
                        .size(17)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Worlds you create in-game will appear here with their icons and last-played dates.",
                        "العوالم التي تنشئها داخل اللعبة ستظهر هنا مع أيقوناتها وتواريخ آخر لعب.",
                    ))
                    .size(13)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .padding(30)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card),
        ]
        .spacing(12)
        .into();
    }

    let rows: Vec<Element<'static>> = worlds
        .iter()
        .map(|world| {
            let icon: Element<'static> = match world
                .icon
                .as_deref()
                .and_then(|p| crate::menu_renderer::cached_local_image(p, 128))
                .or_else(|| instance_icon_handle("grass"))
            {
                Some(handle) => widget::image(handle).width(52).into(),
                None => icons::globe_s(26).into(),
            };
            let world_path = world.path.clone();
            let world_name = world.name.clone();
            let last_played = format!(
                "{} {}",
                tr(lang, "Last played:", "آخر لعب:"),
                format_datetime(world.modified)
            );
            let backup_label = tr(lang, "Backup", "نسخ احتياطي").to_owned();
            let open_label = tr(lang, "Open", "فتح").to_owned();

            widget::container(
                row![
                    widget::container(icon)
                        .padding(4)
                        .style(LauncherTheme::style_card_inner),
                    column![
                        widget::text(world_name)
                            .size(15)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text(last_played)
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    widget::button(
                        row![
                            icons::folder_s(12),
                            widget::text(open_label)
                                .size(12)
                                .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 12])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::CoreOpenPath(world_path.clone())),
                    widget::button(
                        row![
                            icons::floppydisk_s(12),
                            widget::text(backup_label)
                                .size(12)
                                .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 14])
                    .style(LauncherTheme::style_button_primary)
                    .on_press(Message::WorldBackup(world_path)),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding(12)
            .width(Length::Fill)
            .style(LauncherTheme::style_card)
            .into()
        })
        .collect();

    column![
        header,
        widget::scrollable(widget::column(rows).spacing(10))
            .height(Length::Fill)
            .width(Length::Fill),
    ]
    .spacing(12)
    .into()
}

/// Actionable hints derived from a crashed game's log lines.
fn crash_hints(log: &[String], lang: &str) -> Vec<&'static str> {
    let contains = |needle: &str| log.iter().any(|line| line.contains(needle));
    let mut hints = Vec::new();
    if contains("OutOfMemoryError") || contains("Java heap space") {
        hints.push(tr(
            lang,
            "Out of memory: increase allocated RAM in the Edit tab (try 4-8 GB for modpacks).",
            "نفدت الذاكرة: زد RAM المخصص في تبويب تعديل (جرّب 4-8 GB للحزم).",
        ));
    }
    if contains("NoSuchMethodError") || contains("NoClassDefFoundError") {
        hints.push(tr(
            lang,
            "A mod expects a different Minecraft/loader version. Update or remove the newest mod.",
            "مود يتوقع إصدار ماين كرافت/محمّل مختلف. حدّث أو احذف أحدث مود.",
        ));
    }
    if contains("Mixin") && contains("failed") {
        hints.push(tr(
            lang,
            "A Mixin/mod failed to apply — usually a broken or incompatible mod. Check the newest mods first.",
            "فشل تطبيق Mixin/مود — غالبًا مود معطّل أو غير متوافق. افحص أحدث المودات أولًا.",
        ));
    }
    if contains("Failed to create window")
        || contains("GLFW error")
        || contains("Could not create pixel format")
    {
        hints.push(tr(
            lang,
            "Graphics/display problem: update your GPU drivers, or try the OpenGL backend in Settings.",
            "مشكلة رسوميات/عرض: حدّث تعريفات كرت الشاشة، أو جرّب OpenGL من الإعدادات.",
        ));
    }
    if contains("ModResolutionException") || contains("incompatible") {
        hints.push(tr(
            lang,
            "Conflicting mod versions detected. Open the Mods page and check for updates/duplicates.",
            "اكتُشفت تعارضات بين إصدارات المودات. افتح صفحة المودات وافحص التحديثات/التكرار.",
        ));
    }
    hints
}

fn collect_instances(nodes: &[SidebarNode], out: &mut Vec<(Arc<str>, InstanceKind)>) {
    for node in nodes {
        match &node.kind {
            SidebarNodeKind::Instance(kind) => out.push((node.name.clone(), *kind)),
            SidebarNodeKind::Folder(folder) => collect_instances(&folder.children, out),
        }
    }
}

/// Card grid of all instances, shown on the home screen when nothing is
/// selected yet.
fn get_instance_cards(launcher: &Launcher) -> Option<Element<'static>> {
    let sidebar = launcher.config.sidebar.as_ref()?;
    let mut instances: Vec<(Arc<str>, InstanceKind)> = Vec::new();
    collect_instances(&sidebar.list, &mut instances);
    if instances.is_empty() {
        return None;
    }

    let lang = launcher.config.c_language();
    let cards: Vec<Element<'static>> = instances
        .iter()
        .map(|(name, kind)| {
            let inst = Instance::new(name, *kind);
            let icon = instance_icon_handle(instance_icon_id(&inst).as_deref().unwrap_or(""))
                .or_else(|| instance_icon_handle(edition_icon_id(*kind)))
                .unwrap_or_else(|| instance_icon_handle("grass").unwrap());
            let badge = instance_loader_badge(&inst, lang);

            widget::button(
                column![
                    widget::container(widget::image(icon).width(48))
                        .padding(8)
                        .style(LauncherTheme::style_card_inner),
                    widget::text(name.to_string())
                        .size(14)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .wrapping(widget::text::Wrapping::None)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::container(
                        widget::text(badge)
                            .size(10)
                            .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([2, 8])
                    .style(LauncherTheme::style_badge),
                ]
                .spacing(7)
                .align_x(Alignment::Center),
            )
            .width(156)
            .padding([14, 12])
            .style(LauncherTheme::style_button_glass)
            .on_press(MainMenuMessage::InstanceSelected(inst).into())
            .into()
        })
        .collect();

    Some(
        column![
            widget::text(tr(lang, "Your instances", "نسخك"))
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::scrollable(widget::row(cards).spacing(12).padding(4).wrap())
                .height(Length::Fill)
                .width(Length::Fill),
        ]
        .spacing(10)
        .into(),
    )
}

fn get_command_palette(query: &str, selected: Option<&Instance>, lang: &str) -> Element<'static> {
    let mut commands: Vec<(&'static str, &'static str, &'static str, Message)> = Vec::new();
    if let Some(selected) = selected {
        commands.extend([
            (
                "Launch / Play instance",
                "تشغيل النسخة",
                "Enter",
                LaunchMessage::Start.into(),
            ),
            (
                "Play tab",
                "تبويب اللعب",
                "Ctrl+1",
                MainMenuMessage::ChangeTab(LaunchTab::Buttons).into(),
            ),
            (
                "Edit instance",
                "تعديل النسخة",
                "Ctrl+2",
                MainMenuMessage::ChangeTab(LaunchTab::Edit).into(),
            ),
            (
                "Logs",
                "السجلات",
                "Ctrl+3",
                MainMenuMessage::ChangeTab(LaunchTab::Log).into(),
            ),
            (
                "Files",
                "الملفات",
                "Ctrl+4",
                MainMenuMessage::ChangeTab(LaunchTab::Files).into(),
            ),
            (
                "Screenshots",
                "اللقطات",
                "Ctrl+5",
                MainMenuMessage::ChangeTab(LaunchTab::Screenshots).into(),
            ),
            (
                "Worlds",
                "العوالم",
                "Ctrl+6",
                MainMenuMessage::ChangeTab(LaunchTab::Worlds).into(),
            ),
            ("Manage Mods", "إدارة المودات", "", ManageModsMessage::Open.into()),
            (
                "Open instance folder",
                "فتح مجلد النسخة",
                "",
                Message::CoreOpenPath(selected.get_dot_minecraft_path()),
            ),
            (
                "Export instance",
                "تصدير النسخة",
                "",
                Message::ExportInstanceOpen,
            ),
        ]);
    }
    commands.extend([
        (
            "New instance",
            "نسخة جديدة",
            "Ctrl+N",
            CreateInstanceMessage::ScreenOpen(InstanceKind::Client).into(),
        ),
        (
            "Global Mods Library",
            "مكتبة المودات الشاملة",
            "",
            Message::ModsLibrary(crate::state::mods_library::ModsLibraryMessage::Open),
        ),
        (
            "Search instances",
            "البحث في النسخ",
            "Ctrl+F",
            MainMenuMessage::Modal(Some(LaunchModal::SSearch(String::new()))).into(),
        ),
        (
            "Toggle sidebar",
            "إخفاء / إظهار الشريط الجانبي",
            "Ctrl+B",
            MainMenuMessage::ToggleSidebar.into(),
        ),
        (
            "Settings",
            "الإعدادات",
            "Ctrl+,",
            LauncherSettingsMessage::Open(LauncherSettingsTab::default()).into(),
        ),
    ]);

    let query_lower = query.trim().to_lowercase();
    let matched: Vec<_> = commands
        .into_iter()
        .filter(|(en, ar, shortcut, _)| {
            en.to_lowercase().contains(&query_lower)
                || ar.contains(query.trim())
                || shortcut.to_lowercase().contains(&query_lower)
        })
        .take(9)
        .collect();

    let wrap_cmd = |msg: Message| -> Message {
        if matches!(msg, Message::MainMenu(MainMenuMessage::Modal(Some(_)))) {
            msg
        } else {
            Message::Multiple(vec![msg, MainMenuMessage::Modal(None).into()])
        }
    };

    let first_submit = matched.first().map(|(_, _, _, msg)| wrap_cmd(msg.clone()));

    let buttons: Vec<Element<'static>> = matched
        .into_iter()
        .enumerate()
        .map(|(idx, (en, ar, shortcut, msg))| {
            let mut label_row = row![
                icons::play_s(11),
                widget::text(tr(lang, en, ar))
                    .size(13)
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            if !shortcut.is_empty() {
                label_row = label_row.push(
                    widget::container(
                        widget::text(shortcut)
                            .font(FONT_MONO)
                            .size(10)
                            .style(tsubtitle),
                    )
                    .padding([2, 6])
                    .style(LauncherTheme::style_card_inner),
                );
            }

            widget::button(label_row)
                .width(Length::Fill)
                .padding([7, 10])
                .style(move |t: &LauncherTheme, s| {
                    if idx == 0 {
                        t.style_button_pill(s, true)
                    } else {
                        t.style_button(s, StyleButton::FlatDark)
                    }
                })
                .on_press(wrap_cmd(msg))
                .into()
        })
        .collect();

    let list: Element<'static> = if buttons.is_empty() {
        widget::text(tr(lang, "No matching commands", "لا توجد أوامر مطابقة"))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced)
            .into()
    } else {
        widget::column(buttons).spacing(4).into()
    };

    ctxbox(
        column![
            row![
                icons::search_s(14).style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                }),
                widget::text(tr(lang, "Command Palette", "لوحة الأوامر"))
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            widget::text_input(tr(lang, "Type a command...", "اكتب أمرًا..."), query)
                .on_input(|s| MainMenuMessage::Modal(Some(LaunchModal::CommandPalette(s))).into())
                .on_submit_maybe(first_submit)
                .size(14)
                .padding([8, 12]),
            list,
            widget::text(tr(
                lang,
                "Press Enter to run the top command · Esc to close",
                "اضغط Enter لتشغيل الأمر الأول · Esc للإغلاق",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(8)
        .padding(6)
        .width(460),
    )
    .into()
}

/// Current directory shown in the in-launcher Files tab, per instance dir.
pub(crate) static FILES_CURRENT_DIR: LazyLock<Mutex<HashMap<PathBuf, PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn files_navigate(instance_dir: PathBuf, target: PathBuf) {
    // Prevent navigating outside the instance root directory.
    let clamped = if target.starts_with(&instance_dir) {
        target
    } else {
        instance_dir.clone()
    };
    if let Ok(mut map) = FILES_CURRENT_DIR.lock() {
        map.insert(instance_dir, clamped);
    }
}

fn files_current_dir(instance_dir: &Path, minecraft_dir: &Path) -> PathBuf {
    FILES_CURRENT_DIR
        .lock()
        .ok()
        .and_then(|map| map.get(instance_dir).cloned())
        .filter(|path| path.exists() && path.starts_with(instance_dir))
        .unwrap_or_else(|| minecraft_dir.to_path_buf())
}

// Short-lived directory-listing caches: views re-render on every tick, so
// re-reading the filesystem per frame would waste I/O. Listings refresh
// at most every 2 seconds while a tab is open.
static DIR_LIST_CACHE: LazyLock<Mutex<HashMap<PathBuf, (Instant, Vec<(PathBuf, bool, u64)>)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn files_list(dir: &Path) -> Vec<(PathBuf, bool, u64)> {
    const CACHE_TTL: Duration = Duration::from_secs(2);
    if let Ok(cache) = DIR_LIST_CACHE.lock()
        && let Some((at, entries)) = cache.get(dir)
        && at.elapsed() < CACHE_TTL
    {
        return entries.clone();
    }

    let mut entries: Vec<(PathBuf, bool, u64)> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            entries.push((entry.path(), is_dir, size));
        }
    }
    entries.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| {
            a.0.file_name()
                .unwrap_or_default()
                .cmp(b.0.file_name().unwrap_or_default())
        })
    });

    if let Ok(mut cache) = DIR_LIST_CACHE.lock() {
        cache.insert(dir.to_path_buf(), (Instant::now(), entries.clone()));
    }
    entries
}

static SCREENSHOTS_CACHE: LazyLock<Mutex<HashMap<PathBuf, (Instant, Vec<(PathBuf, SystemTime)>)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn invalidate_screenshots_cache(dir: &Path) {
    if let Ok(mut cache) = SCREENSHOTS_CACHE.lock() {
        cache.remove(dir);
    }
}

fn screenshots_for(dir: &Path) -> Vec<(PathBuf, SystemTime)> {
    const CACHE_TTL: Duration = Duration::from_secs(2);
    if let Ok(cache) = SCREENSHOTS_CACHE.lock()
        && let Some((at, shots)) = cache.get(dir)
        && at.elapsed() < CACHE_TTL
    {
        return shots.clone();
    }

    let mut shots: Vec<(PathBuf, SystemTime)> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            let is_image = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "webp"
                )
            });
            if is_image {
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                shots.push((path, modified));
            }
        }
    }
    shots.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    if let Ok(mut cache) = SCREENSHOTS_CACHE.lock() {
        cache.insert(dir.to_path_buf(), (Instant::now(), shots.clone()));
    }
    shots
}

fn get_tab_screenshots<'a>(selected: &'a Instance, lang: &'a str) -> Element<'a> {
    let dir = selected.get_dot_minecraft_path().join("screenshots");
    let shots = screenshots_for(&dir);

    let header = widget::container(
        row![
            glass_img(&GLASS_SCREENSHOTS, 24),
            widget::text(tr(lang, "Screenshots", "اللقطات"))
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::container(
                widget::text(format!("{} {}", shots.len(), tr(lang, "found", "موجود")))
                    .size(11)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([3, 9])
            .style(LauncherTheme::style_badge),
            horizontal_space(),
            button_with_icon(
                icons::folder_s(13),
                tr(lang, "Open Folder", "فتح المجلد"),
                13,
            )
            .padding([7, 14])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::CoreOpenPath(dir.clone())),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([12, 16])
    .width(Length::Fill)
    .style(LauncherTheme::style_card);

    if shots.is_empty() {
        return column![
            header,
            widget::container(
                column![
                    widget::image(IMG_LOGO.clone()).width(88),
                    widget::text(tr(lang, "No screenshots yet.", "لا لقطات بعد."))
                        .size(17)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Screenshots you take in-game (F2) will appear here.",
                        "اللقطات التي تلتقطها داخل اللعبة (F2) ستظهر هنا.",
                    ))
                    .size(13)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .padding(30)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card),
        ]
        .spacing(12)
        .into();
    }

    let cards: Vec<Element<'static>> = shots
        .iter()
        .map(|(path, modified)| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("screenshot")
                .to_owned();
            let delete_label = tr(lang, "Delete", "حذف").to_owned();
            let thumb: Element<'static> = match crate::menu_renderer::cached_local_image(path, 360)
            {
                Some(handle) => widget::image(handle).width(200).into(),
                None => widget::Space::new(200, 112).into(),
            };
            widget::container(
                column![
                    widget::button(thumb)
                        .padding(0)
                        .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatExtraDark))
                        .on_press(Message::CoreOpenPath(path.clone())),
                    widget::text(name)
                        .size(11)
                        .width(200)
                        .style(|t: &LauncherTheme| t.style_text(Color::Light))
                        .wrapping(widget::text::Wrapping::None)
                        .shaping(widget::text::Shaping::Advanced),
                    row![
                        widget::text(format_datetime(*modified))
                            .size(10)
                            .style(tsubtitle),
                        horizontal_space(),
                        widget::button(
                            widget::text(delete_label)
                                .size(10)
                                .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([3, 8])
                        .style(LauncherTheme::style_button_danger)
                        .on_press(Message::DeleteScreenshot(path.clone())),
                    ]
                    .spacing(6)
                    .width(200)
                    .align_y(Alignment::Center),
                ]
                .spacing(6),
            )
            .padding(10)
            .style(LauncherTheme::style_card)
            .into()
        })
        .collect();

    column![
        header,
        widget::scrollable(widget::row(cards).spacing(12).padding(4).wrap())
            .height(Length::Fill)
            .width(Length::Fill),
    ]
    .spacing(12)
    .into()
}

fn get_tab_files<'a>(selected: &'a Instance, lang: &'a str) -> Element<'a> {
    let minecraft_dir = selected.get_dot_minecraft_path();
    let instance_dir = selected.get_instance_path();
    let current = files_current_dir(&instance_dir, &minecraft_dir);
    let entries = files_list(&current);

    let mut header_col = column![
        row![
            glass_img(&GLASS_FOLDER, 24),
            widget::text(tr(lang, "Files", "الملفات"))
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            horizontal_space(),
            button_with_icon(
                icons::folder_s(13),
                tr(lang, "Open in File Manager", "فتح في مدير الملفات"),
                13,
            )
            .padding([7, 14])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::CoreOpenPath(current.clone())),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        widget::container(
            widget::text(current.display().to_string())
                .size(11)
                .style(tsubtitle)
                .font(FONT_MONO)
                .wrapping(widget::text::Wrapping::None),
        )
        .padding([6, 10])
        .width(Length::Fill)
        .style(LauncherTheme::style_card_inner),
    ]
    .spacing(8);

    if current != instance_dir || current != minecraft_dir {
        let can_go_up = current != instance_dir
            && current
                .parent()
                .is_some_and(|p| p.starts_with(&instance_dir));
        let mut nav = row![].spacing(8);
        if can_go_up && let Some(parent) = current.parent() {
            nav = nav.push(
                button_with_icon(icons::back_s(12), tr(lang, "Up", "أعلى"), 13)
                    .padding([5, 12])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::FilesNavigate(parent.to_path_buf())),
            );
        }
        if current != minecraft_dir {
            nav = nav.push(
                button_with_icon(icons::folder_s(12), ".minecraft", 13)
                    .padding([5, 12])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::FilesNavigate(minecraft_dir.clone())),
            );
        }
        if current != instance_dir {
            nav = nav.push(
                button_with_icon(
                    icons::folder_s(12),
                    tr(lang, "Instance Root", "جذر النسخة"),
                    13,
                )
                .padding([5, 12])
                .style(LauncherTheme::style_button_glass)
                .on_press(Message::FilesNavigate(instance_dir.clone())),
            );
        }
        header_col = header_col.push(nav);
    }

    let header_card = widget::container(header_col)
        .padding([12, 16])
        .width(Length::Fill)
        .style(LauncherTheme::style_card);

    let body: Element<'static> = if entries.is_empty() {
        widget::container(
            widget::text(tr(lang, "This folder is empty.", "هذا المجلد فارغ."))
                .size(13)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding(24)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .style(LauncherTheme::style_card)
        .into()
    } else {
        let rows: Vec<Element<'static>> = entries
            .iter()
            .map(|(path, is_dir, size)| {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_owned();
                let icon = if *is_dir {
                    icons::folder_s(13).style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_primary()),
                    })
                } else {
                    icons::file_s(13).style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                };
                let size_text = if *is_dir {
                    tr(lang, "Folder", "مجلد").to_owned()
                } else {
                    format_file_size(*size)
                };

                widget::button(
                    row![
                        icon,
                        widget::text(name)
                            .size(13)
                            .width(Length::Fill)
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text(size_text)
                            .size(11)
                            .font(FONT_MONO)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .align_y(Alignment::Center)
                    .spacing(10),
                )
                .padding([8, 12])
                .width(Length::Fill)
                .style(LauncherTheme::style_button_glass)
                .on_press(if *is_dir {
                    Message::FilesNavigate(path.clone())
                } else {
                    Message::CoreOpenPath(path.clone())
                })
                .into()
            })
            .collect();

        widget::scrollable(widget::column(rows).spacing(5))
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    };

    column![header_card, body].spacing(12).into()
}

fn get_no_logs_message<'a>(lang: &str) -> Column<'a> {
    column![
        widget::container(
            column![
                glass_img(&GLASS_CONSOLE, 44),
                widget::text(tr(lang, "No logs found yet", "لا سجلات موجودة بعد"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Launch this instance to stream live Minecraft logs here.",
                    "شغّل هذه النسخة لعرض سجلات ماين كرافت المباشرة هنا.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .push_maybe(cfg!(not(target_arch = "x86_64")).then_some(
                widget::text(tr(
                    lang,
                    "This version is experimental.",
                    "هذه النسخة تجريبية.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ))
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .padding(32)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(LauncherTheme::style_card),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
}

fn get_footer_text(lang: &str) -> widget::Column<'static, Message, LauncherTheme> {
    cfg_if! (
        if #[cfg(feature = "simulate_linux_arm64")] {
            let subtext = "(Simulating Linux aarch64)";
        } else if #[cfg(feature = "simulate_linux_arm32")] {
            let subtext = "(Simulating Linux arm32)";
        } else if #[cfg(feature = "simulate_macos_arm64")] {
            let subtext = "(Simulating macOS aarch64)";
        } else if #[cfg(target_arch = "aarch64")] {
            let subtext = tr(lang, "DragonLauncher by AHMADDRAGON (Running on aarch64)", "بواسطة AHMADDRAGON (تعمل على aarch64)");
        } else if #[cfg(target_arch = "arm")] {
            let subtext = tr(lang, "DragonLauncher by AHMADDRAGON (Running on arm32)", "بواسطة AHMADDRAGON (تعمل على arm32)");
        } else if #[cfg(target_arch = "x86")] {
            let subtext = tr(lang, "You are running the 32 bit version.\nTry using the 64 bit version if possible.", "أنت تستخدم نسخة 32-بت.\nجرّب نسخة 64-بت إن أمكن.");
        } else {
            let subtext = tr(lang, "DragonLauncher by AHMADDRAGON", "بواسطة AHMADDRAGON");
        }
    );

    column![
        row![
            horizontal_space(),
            widget::image(IMG_LOGO.clone()).height(24),
            widget::Space::with_width(6),
            widget::text("DragonLauncher")
                .size(12)
                .style(|t: &LauncherTheme| t.style_text(Color::Light)),
            widget::text(format!("v{LAUNCHER_VERSION_NAME}"))
                .size(12)
                .font(FONT_MONO)
                .style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                }),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
        row![
            horizontal_space(),
            widget::text(subtext)
                .shaping(widget::text::Shaping::Advanced)
                .size(10)
                .style(tsubtitle)
        ],
    ]
    .spacing(2)
}

fn get_sidebar_new_button(lang: &str) -> widget::Button<'static, Message, LauncherTheme> {
    widget::button(
        row![
            horizontal_space(),
            icons::new_s(13),
            widget::text(tr(lang, "New Instance", "نسخة جديدة"))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            horizontal_space(),
        ]
        .align_y(Alignment::Center)
        .spacing(8),
    )
    .padding([10, 12])
    .style(LauncherTheme::style_button_primary)
    .on_press(Message::CreateInstance(CreateInstanceMessage::ScreenOpen(
        InstanceKind::Client,
    )))
    .width(Length::Fill)
}
