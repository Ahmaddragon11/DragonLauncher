use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};

use cfg_if::cfg_if;
use frostmark::MarkWidget;
use iced::widget::{column, horizontal_space, row, text_editor, tooltip::Position, vertical_space};
use iced::{Alignment, Length, Padding, widget};
use ql_core::{Instance, InstanceKind, LAUNCHER_VERSION_NAME};

use crate::config::sidebar::{SidebarNode, SidebarNodeKind};

use crate::cli::EXPERIMENTAL_MMC_IMPORT;
use crate::menu_renderer::onboarding::{IMG_LOGO, x86_warning};
use crate::menu_renderer::{
    CTXI_SIZE, Column, FONT_MONO, barthin, ctx_button_icon, ctxbox, sidebar, tsubtitle,
    view_info_message,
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

pub const TAB_BUTTON_WIDTH: f32 = 64.0;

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
            // Icons enlarged (+6px) so the glass pack art reads clearly.
            glass_img(handle, icon_height + 6),
            widget::text(label)
                .size(font_size)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 14])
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
            // Collapsed: slim rail on the sidebar side (right in Arabic RTL,
            // left otherwise) + content at full width.
            let rail = widget::container(
                column![
                    tooltip(
                        widget::button(icons::back_s(16))
                            .padding([6, 10])
                            .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
                            .on_press(MainMenuMessage::ToggleSidebar.into()),
                        tr(lang, "Expand sidebar", "توسيع الشريط الجانبي"),
                        Position::Bottom,
                    ),
                    get_sidebar_settings_button(lang),
                ]
                .spacing(6)
                .padding(6),
            )
            .width(52)
            .height(Length::Fill)
            .style(|t: &LauncherTheme| t.style_container_bg(0.0, Some(Color::ExtraDark)));
            let content = widget::container(
                widget::mouse_area(self.get_tab(menu)).on_press(Message::CoreHideModal),
            )
            .width(Length::Fill)
            .height(Length::Fill);
            if menu.sidebar_rtl {
                row![content, rail].width(Length::Fill).height(Length::Fill).into()
            } else {
                row![rail, content].width(Length::Fill).height(Length::Fill).into()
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
            .push_maybe(Self::sidebar_context_menu(menu, self.config.c_language()))
            .push_maybe(self.sidebar_drag_tooltip(menu))
            .into()
    }

    fn get_tab<'a>(&'a self, menu: &'a MenuLaunch) -> Element<'a> {
        let decor = self.config.uses_system_decorations();

        let tab_body = if let Some(selected) = &self.selected_instance {
            match menu.tab {
                LaunchTab::Buttons => self.get_tab_main(menu, selected),
                LaunchTab::Log => self.get_tab_logs(menu, selected.kind).into(),
                LaunchTab::Screenshots => get_tab_screenshots(selected, self.config.c_language()),
                LaunchTab::Worlds => get_tab_worlds(selected, self.config.c_language()),
                LaunchTab::Files => get_tab_files(selected, self.config.c_language()),
                LaunchTab::Edit => {
                    if let Some(menu) = &menu.edit_instance {
                        menu.view(selected, self.custom_jar.as_ref())
                    } else {
                        column![
                            widget::text(tr(
                                self.config.c_language(),
                                "Error: This instance hadn't finished downloading, or files are missing\n(Couldn't read config.json)",
                                "خطأ: لم ينتهِ تنزيل هذه النسخة، أو ملفات مفقودة\n(تعذّرت قراءة config.json)",
                            ))
                            .shaping(widget::text::Shaping::Advanced),
                            button_with_icon(
                                icons::bin(),
                                tr(
                                    self.config.c_language(),
                                    "Delete Instance",
                                    "حذف النسخة",
                                ),
                                16,
                            )
                                .on_press(Message::DeleteInstanceMenu)
                        ]
                        .padding(10)
                        .spacing(10)
                        .into()
                    }
                }
            }
        } else {
            column![
                widget::image(IMG_LOGO.clone()).width(128),
                widget::text(if self.instances.list_has_no_instances() {
                    tr(
                        self.config.c_language(),
                        "Click \"New Instance\" to create your first Minecraft instance",
                        "اضغط «نسخة جديدة» لإنشاء أول نسخة ماين كرافت",
                    )
                } else {
                    tr(
                        self.config.c_language(),
                        "Select an instance to get started",
                        "اختر نسخة للبدء",
                    )
                })
                .size(16)
                .shaping(widget::text::Shaping::Advanced)
                .style(|t: &LauncherTheme| t.style_text(Color::Mid))
            ]
            .push_maybe(cfg!(target_arch = "x86").then(x86_warning))
            .push_maybe(get_instance_cards(self))
            .push(vertical_space())
            .push(get_footer_text(self.config.c_language()))
            .padding(16)
            .spacing(10)
            .into()
        };

        let mmc_import = EXPERIMENTAL_MMC_IMPORT.read().unwrap();

        widget::stack!(
            column![
                menu.get_tab_selector(decor, self.config.c_language()),
                widget::horizontal_rule(1).style(barthin)
            ]
            .push_maybe(
                menu.message
                    .as_ref()
                    .map(|n| view_info_message(n, MainMenuMessage::SetInfoMessage(None).into()))
            )
            .push(
                // Uniform breathing room around every tab page so content
                // reads as organized sections, not one long article column.
                widget::container(tab_body)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(12)
                    .style(|t: &LauncherTheme| t.style_container_bg(0.0, None)),
            )
        )
        .push_maybe(if let Some(LaunchModal::InstanceOptions) = &menu.modal {
            Some(
                column![
                    vertical_space(),
                    ctxbox(
                        column![
                            // Not ready for production yet
                            // ctx_button_icon(icons::file_zip_s(CTXI_SIZE), "Export Instance")
                            //     .on_press(Message::ExportInstanceOpen),
                            ctx_button_icon(
                                icons::file_gear_s(CTXI_SIZE),
                                tr(self.config.c_language(), "Create Shortcut", "إنشاء اختصار",),
                            )
                            .on_press(ShortcutMessage::Open.into()),
                        ]
                        .push_maybe(mmc_import.then_some(widget::horizontal_rule(1)))
                        .push_maybe(mmc_import.then(|| {
                            widget::button(import_description(self.config.c_language()))
                                .width(Length::Fill)
                                .style(|t: &LauncherTheme, s| {
                                    t.style_button(s, StyleButton::FlatDark)
                                })
                                .padding(2)
                                .on_press(CreateInstanceMessage::Import.into())
                        }))
                        .spacing(4)
                    )
                    .width(150),
                    widget::Space::with_height(26)
                ]
                .padding(16),
            )
        } else {
            None
        })
        .push_maybe(
            if let Some(LaunchModal::CommandPalette(query)) = &menu.modal {
                Some(widget::center(get_command_palette(
                    query,
                    self.selected_instance.as_ref(),
                    self.config.c_language(),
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

        let main_buttons = row![
            if selected.is_server() {
                self.get_server_play_button(selected)
            } else {
                self.get_client_play_button(selected)
            },
            Self::get_mods_button(lang),
            Self::get_files_button(lang),
        ]
        .spacing(8)
        .wrap();

        let notes: Element = match &menu.notes {
            None => vertical_space().into(),
            Some(InstanceNotes::Viewing { content, .. }) if content.trim().is_empty() => {
                column![
                    widget::text(tr(lang, "Notes", "الملاحظات"))
                        .size(16)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "No notes yet. Use \"Edit Notes\" below to add a note for this instance — Markdown is supported.",
                        "لا ملاحظات بعد. استخدم «تعديل الملاحظات» بالأسفل لإضافة ملاحظة — Markdown مدعوم.",
                    ))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(5)
                .into()
            }
            Some(InstanceNotes::Viewing { mark_state, .. }) => column![
                widget::text(tr(lang, "Notes", "الملاحظات"))
                    .size(16)
                    .shaping(widget::text::Shaping::Advanced),
                widget::scrollable(
                    column![MarkWidget::new(mark_state).heading_scale(0.7).text_size(14)]
                        .padding(5),
                )
                .width(Length::Fill)
                .height(Length::Fill),
            ]
            .spacing(5)
            .into(),
            Some(InstanceNotes::Editing { text_editor, .. }) => {
                return column![
                    widget::text(tr(lang, "Editing Notes", "تعديل الملاحظات"))
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced),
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
                        button_with_icon(
                            icons::floppydisk_s(14),
                            tr(lang, "Save", "حفظ"),
                            14,
                        )
                            .on_press(NotesMessage::SaveEdit.into()),
                        button_with_icon(
                            icons::close_s(14),
                            tr(lang, "Cancel", "إلغاء"),
                            14,
                        )
                            .on_press(NotesMessage::CancelEdit.into()),
                    ]
                    .spacing(5)
                ]
                .padding(10)
                .spacing(10)
                .into();
            }
        };

        // Header hierarchy: tiled instance icon, larger mono name, and the
        // running state as a single accent pill instead of loose icon+text.
        let header_icon: Option<Element> = instance_icon_id(selected)
            .and_then(|id| instance_icon_handle(&id))
            .or_else(|| instance_icon_handle(edition_icon_id(selected.kind)))
            .map(|handle| {
                widget::container(widget::image(handle).width(40))
                    .padding(6)
                    .style(|t: &LauncherTheme| t.style_container_bg(8.0, Some(Color::Dark)))
                    .into()
            });
        let running_pill: Option<Element> = is_running.then(|| {
            widget::container(
                row![
                    icons::play_s(12),
                    widget::text(tr(lang, "Running...", "تعمل..."))
                        .size(13)
                        .style(|t: &LauncherTheme| t.style_text(Color::Mid))
                        .font(FONT_MONO)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([3, 10])
            .style(|t: &LauncherTheme| {
                t.style_container_bg_semiround([true; 4], Some((Color::Dark, 1.0)))
            })
            .into()
        });

        let mut content = column![
            row![]
                .push_maybe(header_icon)
                .push_maybe({
                    let skin = instance_skin_path(&selected.get_instance_path());
                    skin.exists()
                        .then(|| widget::image(widget::image::Handle::from_path(skin)).height(44))
                })
                .push(widget::text(selected.get_name()).font(FONT_MONO).size(22))
                .push_maybe(running_pill)
                .spacing(12)
                .align_y(Alignment::Center),
            main_buttons,
        ];

        {
            let minecraft_dir = selected.get_dot_minecraft_path();
            let mods_count = files_list(&minecraft_dir.join("mods"))
                .iter()
                .filter(|entry| !entry.1)
                .count();
            let worlds_count = worlds_for(&minecraft_dir).len();
            let shots_count = screenshots_for(&minecraft_dir.join("screenshots")).len();
            content = content.push(
                widget::text(format!(
                    "{}",
                    tr(
                        lang,
                        &format!(
                            "{mods_count} mods · {worlds_count} worlds · {shots_count} screenshots"
                        ),
                        &format!("{mods_count} مودات · {worlds_count} عوالم · {shots_count} لقطات"),
                    )
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            );
        }

        if let Some(message) = self
            .library_recv
            .as_ref()
            .and_then(|n| n.message.as_deref())
        {
            content = content.push(widget::text(message).size(12).style(tsubtitle));
        }

        content
            .push(notes)
            .push(
                row![
                    row![
                        widget::button(icons::lines_s(10)).padding([5, 8]).on_press(
                            MainMenuMessage::Modal(Some(LaunchModal::InstanceOptions)).into()
                        ),
                        widget::button(
                            row![
                                icons::edit_s(10),
                                widget::text(tr(lang, "Edit Notes", "تعديل الملاحظات"))
                                    .size(12)
                                    .style(tsubtitle)
                                    .shaping(widget::text::Shaping::Advanced)
                            ]
                            .align_y(Alignment::Center)
                            .spacing(8),
                        )
                        .padding([4, 8])
                        .on_press(NotesMessage::OpenEdit.into()),
                    ]
                    .spacing(5),
                    get_footer_text(self.config.c_language()),
                ]
                .align_y(Alignment::End),
            )
            .padding(16)
            .spacing(10)
            .into()
    }

    fn get_mods_button(lang: &str) -> widget::Button<'static, Message, LauncherTheme> {
        glass_button(&GLASS_MODS, tr(lang, "Mods", "المودات"), 15, 20)
            .padding([8, 14])
            .on_press(ManageModsMessage::Open.into())
            .width(118)
    }

    fn get_tab_logs<'element>(
        &'element self,
        // TODO: wtf is this doing here
        _menu: &'element MenuLaunch,
        kind: InstanceKind,
    ) -> widget::Column<'element, Message, LauncherTheme> {
        const TEXT_SIZE: f32 = 12.0;

        let State::Launch(menu) = &self.state else {
            return get_no_logs_message(self.config.c_language());
        };
        let Some(log_state) = &menu.log_state else {
            return get_no_logs_message(self.config.c_language());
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
            return get_no_logs_message(self.config.c_language());
        };

        let log = widget::text_editor(&log_state.content)
            .font(FONT_MONO)
            .size(TEXT_SIZE)
            .height(Length::Fill)
            .on_action(|a| GameLogMessage::Action(a).into());

        let lang = self.config.c_language();
        let small_button = |i, t| button_with_icon(i, t, 12).padding([4, 8]);

        column![
            row![
                small_button(icons::file_s(12), tr(lang, "Copy Log", "نسخ السجل"),)
                    .on_press(GameLogMessage::Copy.into()),
                small_button(
                    icons::upload_s(12),
                    tr(lang, "Share Logs (mclo.gs)", "مشاركة السجل (mclo.gs)"),
                )
                .on_press_maybe(
                    (!log_data.is_empty() && !menu.is_uploading_mclogs)
                        .then_some(GameLogMessage::Upload.into())
                ),
            ]
            .spacing(7),
            row![
                widget::text(tr(
                    lang,
                    " Having issues? Copy and send the game log for support",
                    " تواجه مشكلة؟ انسخ سجل اللعبة وأرسله للدعم",
                ))
                .size(12)
                .width(Length::Fill)
                .shaping(widget::text::Shaping::Advanced),
                widget::mouse_area(widget::container(icons::arrow_up_s(12))).on_press(
                    GameLogMessage::Action(text_editor::Action::Move(text_editor::Motion::PageUp))
                        .into()
                ),
                widget::mouse_area(widget::container(icons::arrow_down_s(12))).on_press(
                    Message::GameLog(GameLogMessage::Action(text_editor::Action::Move(
                        text_editor::Motion::PageDown
                    )))
                ),
            ]
        ]
        .push_maybe(has_crashed.then_some({
            let hints = crash_hints(&log_data, lang);
            column![
                widget::text(format!(
                    "{}",
                    match kind {
                        InstanceKind::Client => {
                            tr(lang, "The game has crashed!", "انهارت اللعبة!")
                        }
                        InstanceKind::Server => {
                            tr(lang, "The server has crashed!", "انهار السيرفر!")
                        }
                    }
                ))
                .size(18)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .push_maybe(
                (!hints.is_empty()).then_some(
                    column![
                        widget::text(tr(lang, "Possible causes & fixes:", "أسباب محتملة وحلول:"))
                            .size(13)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        widget::column(hints.iter().map(|hint| {
                            widget::text(format!("• {hint}"))
                                .size(12)
                                .style(tsubtitle)
                                .into()
                        }))
                        .spacing(2),
                    ]
                    .spacing(3),
                ),
            )
            .spacing(5)
        }))
        .push_maybe(
            matches!(kind, InstanceKind::Server).then_some(
                widget::text_input(tr(lang, "Enter command...", "أدخل أمرًا..."), command)
                    .on_input(Message::ServerCommandEdit)
                    .on_submit(Message::ServerCommandSubmit)
                    .width(190),
            ),
        )
        .push(log)
        .padding(10)
        .spacing(5)
    }

    fn get_sidebar<'a>(&'a self, menu: &'a MenuLaunch) -> Element<'a> {
        let decor = self.config.uses_system_decorations();

        let list = if let Some(sidebar) = &self.config.sidebar {
            widget::column(
                sidebar
                    .list
                    .iter()
                    .map(|node| self.get_node_rendered(menu, node, sidebar::NodeMode::InTree(0))),
            )
            .push(widget::Space::with_height(10))
        } else {
            let dots = ".".repeat((self.tick_timer % 3) + 1);
            column![
                widget::text(format!(
                    "{}{dots}",
                    tr(self.config.c_language(), "Loading", "جارٍ التحميل")
                ))
                .shaping(widget::text::Shaping::Advanced)
            ]
            .padding(10)
        };

        let list = column![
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
            widget::horizontal_rule(1).style(|t: &LauncherTheme| t.style_rule(Color::Dark, 1)),
            self.get_accounts_bar(),
        ]
        .spacing(5)
        .width(Length::Fill);

        let search = if let Some(LaunchModal::SSearch(search)) = &menu.modal {
            Some(
                column![
                    search_input(search, self.config.c_language()),
                    widget::text(format!(
                        " {} {}",
                        8,
                        tr(self.config.c_language(), "results found", "نتائج موجودة")
                    ))
                    .size(10)
                    .style(|t: &LauncherTheme| t.style_text(Color::Mid))
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .padding([5, 4])
                .spacing(4),
            )
        } else {
            None
        };

        widget::container(
            column![
                row![
                    get_sidebar_new_button(self.config.c_language()),
                    get_sidebar_search_button(search.is_some(), self.config.c_language()),
                    get_sidebar_new_folder_button(self.config.c_language()),
                    get_sidebar_settings_button(self.config.c_language()),
                    tooltip(
                        widget::button(icons::back_s(14))
                            .padding([4, 8])
                            .style(|t: &LauncherTheme, s| {
                                t.style_button(s, StyleButton::RoundDark)
                            })
                            .on_press(MainMenuMessage::ToggleSidebar.into()),
                        tr(
                            self.config.c_language(),
                            "Collapse sidebar",
                            "طي الشريط الجانبي"
                        ),
                        Position::Bottom,
                    )
                ]
                .padding(3)
                .spacing(3)
            ]
            .push_maybe(search)
            .push(
                widget::text(tr(self.config.c_language(), "Instances", "النسخ"))
                    .size(13)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .push(list),
        )
        .height(Length::Fill)
        .style(move |t: &LauncherTheme| {
            // Rounded outer top corner: left in LTR, right in RTL.
            let rtl = self.config.c_language() == "ar";
            t.style_container_bg_semiround(
                if rtl {
                    [false, !decor, false, false]
                } else {
                    [!decor, false, false, false]
                },
                Some((Color::ExtraDark, 1.0)),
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
                icons::play_s(12),
                widget::Space::with_width(16),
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
        .width(Length::Fill)
        .into();

        let lang = self.config.c_language();
        column![
            row![
                widget::text(tr(lang, " Accounts:", " الحسابات:"))
                    .size(14)
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced)
            ]
            .push_maybe(
                (!self.accounts.has_selected_offline()).then_some(
                    widget::button(widget::text(tr(lang, "Logout", "تسجيل الخروج")).size(11))
                        .padding(3)
                        .on_press(AccountMessage::LogoutCheck.into())
                        .style(|n: &LauncherTheme, status| n
                            .style_button(status, StyleButton::FlatExtraDark))
                )
            ),
            dropdown
        ]
        .push_maybe(
            self.accounts.has_selected_offline().then_some(
                widget::text_input(
                    tr(lang, "Enter username...", "أدخل اسم المستخدم..."),
                    &self.config.username,
                )
                .on_input(|t| MainMenuMessage::UsernameSet(t).into())
                .width(Length::Fill),
            ),
        )
        .padding(Padding::from(5).top(0).bottom(7))
        .spacing(5)
        .into()
    }

    fn get_client_play_button(
        &'_ self,
        selected: &Instance,
    ) -> widget::Tooltip<'_, Message, LauncherTheme> {
        let lang = self.config.c_language();
        let play_button = glass_button(&GLASS_PLAY, tr(lang, "Play", "العب"), 17, 22)
            .padding([10, 20])
            .width(132);
        let is_offline = self.accounts.has_selected_offline();

        if self.config.username.is_empty() && is_offline {
            tooltip(
                play_button,
                tr(lang, "Username is empty!", "اسم المستخدم فارغ!"),
                Position::Bottom,
            )
        } else if self.config.username.contains(' ') && is_offline {
            tooltip(
                play_button,
                tr(
                    lang,
                    "Username contains spaces!",
                    "اسم المستخدم يحتوي مسافات!",
                ),
                Position::Bottom,
            )
        } else if self.instances.is_running(selected) {
            tooltip(
                glass_button(&GLASS_PLAY, tr(lang, "Kill", "إيقاف"), 17, 22)
                    .padding([10, 20])
                    .on_press(LaunchMessage::Kill.into())
                    .width(132),
                shortcut_ctrl("Backspace"),
                Position::Bottom,
            )
        } else if self.is_launching_game {
            tooltip(
                glass_button(&GLASS_PLAY, "...", 17, 22)
                    .padding([10, 20])
                    .width(132),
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

    fn get_files_button(lang: &str) -> widget::Button<'_, Message, LauncherTheme> {
        // Opens the in-launcher file browser tab; the system file manager
        // is available from a dedicated button inside that tab.
        glass_button(&GLASS_FOLDER, tr(lang, "Files", "الملفات"), 16, 20)
            .padding([8, 14])
            .on_press(MainMenuMessage::ChangeTab(LaunchTab::Files).into())
            .width(118)
    }

    fn get_server_play_button(
        &self,
        selected: &Instance,
    ) -> widget::Tooltip<'_, Message, LauncherTheme> {
        let lang = self.config.c_language();
        if self.instances.is_running(selected) {
            tooltip(
                glass_button(&GLASS_PLAY, tr(lang, "Stop", "إيقاف"), 17, 22)
                    .padding([10, 20])
                    .width(132)
                    .on_press(LaunchMessage::Kill.into()),
                shortcut_ctrl("Escape"),
                Position::Bottom,
            )
        } else if self.is_launching_game {
            tooltip(
                glass_button(&GLASS_PLAY, "...", 17, 22)
                    .padding([10, 20])
                    .width(132),
                tr(lang, "Starting server...", "جارٍ بدء السيرفر..."),
                Position::Bottom,
            )
        } else {
            tooltip(
                glass_button(&GLASS_PLAY, tr(lang, "Start", "بدء"), 17, 22)
                    .padding([10, 20])
                    .width(132)
                    .on_press(LaunchMessage::Start.into()),
                tr(
                    lang,
                    "By starting the server, you agree to the EULA",
                    "ببدء السيرفر أنت توافق على EULA",
                ),
                Position::Bottom,
            )
        }
    }
}

fn search_input<'a>(search: &'a str, lang: &'a str) -> widget::Stack<'a, Message, LauncherTheme> {
    widget::stack!(
        widget::text_input(tr(lang, "Type to search...", "اكتب للبحث..."), search)
            .on_input(|s| MainMenuMessage::Modal(Some(LaunchModal::SSearch(s))).into())
            .size(14)
            .padding([4, 8]),
        column![
            widget::Row::new()
                .push_maybe((!search.is_empty()).then(|| {
                    widget::button(icons::close_s(10))
                        .padding([3, 6])
                        .style(move |n, status| n.style_button(status, StyleButton::RoundDark))
                        .on_press(
                            MainMenuMessage::Modal(Some(LaunchModal::SSearch(String::new())))
                                .into(),
                        )
                }))
                .align_y(Alignment::Center)
                .height(Length::Fill)
        ]
        .padding(2)
        .width(Length::Fill)
        .align_x(Alignment::End)
    )
}

fn get_sidebar_settings_button(lang: &str) -> widget::Tooltip<'static, Message, LauncherTheme> {
    tooltip(
        widget::button(icons::gear_s(14))
            .padding([4, 8])
            .style(move |n, status| n.style_button(status, StyleButton::RoundDark))
            .on_press(LauncherSettingsMessage::Open(LauncherSettingsTab::default()).into()),
        tr(lang, "Settings", "الإعدادات"),
        Position::Bottom,
    )
}

fn get_sidebar_new_folder_button(lang: &str) -> widget::Tooltip<'static, Message, LauncherTheme> {
    tooltip(
        widget::button(icons::folder_s(14))
            .padding([4, 8])
            .style(move |n, status| n.style_button(status, StyleButton::RoundDark))
            .on_press(SidebarMessage::NewFolder(None).into()),
        tr(lang, "New folder", "مجلد جديد"),
        Position::Bottom,
    )
}

fn get_sidebar_search_button(
    is_searching: bool,
    lang: &str,
) -> widget::Tooltip<'static, Message, LauncherTheme> {
    tooltip(
        widget::button(icons::search_s(14))
            .padding([4, 8])
            .style(move |n, status| {
                n.style_button(
                    status,
                    if is_searching {
                        StyleButton::Round
                    } else {
                        StyleButton::RoundDark
                    },
                )
            })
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
            tr(lang, "Search instances", "بحث النسخ")
        },
        Position::Bottom,
    )
}

impl MenuLaunch {
    fn get_tab_selector(&'_ self, decor: bool, lang: &str) -> Element<'_> {
        let sidebar_toggle = tooltip(
            widget::button(icons::back_s(14))
                .padding([4, 8])
                .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
                .on_press(MainMenuMessage::ToggleSidebar.into()),
            if self.sidebar_collapsed {
                tr(lang, "Expand sidebar", "توسيع الشريط الجانبي")
            } else {
                tr(lang, "Collapse sidebar", "طي الشريط الجانبي")
            },
            Position::Bottom,
        );
        let tab_bar = row![widget::Space::with_width(5), sidebar_toggle]
            .extend(
                [
                    LaunchTab::Buttons,
                    LaunchTab::Edit,
                    LaunchTab::Log,
                    LaunchTab::Files,
                    LaunchTab::Screenshots,
                    LaunchTab::Worlds,
                ]
                .into_iter()
                .map(|n| render_tab_button(n, decor, self, lang)),
            )
            // .push_maybe(window_handle_buttons)
            // .height(tab_height(decor) + decorh(decor))
            .width(Length::Fill)
            .align_y(Alignment::End)
            .wrap();

        widget::mouse_area(
            widget::container(tab_bar)
                .width(Length::Fill)
                .style(move |n| {
                    n.style_container_bg_semiround(
                        [false, !decor, false, false],
                        Some((Color::ExtraDark, 1.0)),
                    )
                }),
        )
        .on_press(WindowMessage::Dragged.into())
        .into()
    }
}

fn render_tab_button<'a>(
    tab: LaunchTab,
    decor: bool,
    menu: &'a MenuLaunch,
    lang: &str,
) -> Element<'a> {
    let padding = Padding {
        top: 4.0,
        right: 5.0,
        bottom: if decor { 5.0 } else { 7.0 },
        left: 5.0,
    };

    let is_warn = if let LaunchTab::Log = tab {
        menu.message
            .as_ref()
            .is_some_and(|n| n.text.contains("crashed!"))
    } else {
        false
    };

    // Text hierarchy mirrors the button states: the active tab reads
    // `Light`, the crash-warning tab takes the `Mid` accent, and the rest
    // stay muted at `SecondLight`. Explicit text styles also keep the
    // selected label readable in the button's disabled (selected) state.
    let label_color = if is_warn {
        Color::Mid
    } else if menu.tab == tab {
        Color::Light
    } else {
        Color::SecondLight
    };
    let txt = widget::text(tab.label(lang))
        .shaping(widget::text::Shaping::Advanced)
        .size(14)
        .style(move |t: &LauncherTheme| t.style_text(label_color))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::End);

    widget::button(
        row![glass_img(tab_glass_icon(tab), 20), txt]
            .spacing(6)
            .align_y(Alignment::Center),
    )
    .style(move |n: &LauncherTheme, status| {
        // DragonLauncher pill tabs: fully rounded on all corners.
        let shape = [!decor, !decor, !decor, !decor];
        n.style_button(
            status,
            if is_warn {
                StyleButton::SemiWarnExtraDark(shape)
            } else {
                StyleButton::SemiExtraDark(shape)
            },
        )
    })
    .on_press_maybe((menu.tab != tab).then_some(MainMenuMessage::ChangeTab(tab).into()))
    .width(if tab == LaunchTab::Screenshots {
        112.0
    } else if tab == LaunchTab::Worlds {
        92.0
    } else {
        TAB_BUTTON_WIDTH + 20.0
    })
    .height(if decor { 31.0 } else { 28.0 })
    .padding(padding)
    .into()
}

/// Ready-made per-instance icons styled like Minecraft blocks (procedural
/// pixel-art textures in `assets/instance_icons/`).
pub(crate) const INSTANCE_ICON_CHOICES: &[(&str, &str)] = &[
    // Edition icons (bundled glass pack, 128px) for customizing an instance
    // by its Minecraft edition/purpose, offered before the block textures.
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
    ("tnt", "TNT"),
    ("diamond_ore", "Diamond Ore"),
    ("glowstone", "Glowstone"),
    ("crafting", "Crafting Table"),
    ("bookshelf", "Bookshelf"),
    ("creeper", "Creeper"),
    ("pumpkin", "Pumpkin"),
    ("chest", "Chest"),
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

pub(crate) fn instance_icon_handle(id: &str) -> Option<widget::image::Handle> {
    let bytes: &[u8] = match id {
        "edition_java" => {
            include_bytes!("../../../assets/packs/glass-icons-128/11_java.png").as_slice()
        }
        "edition_vanilla" => {
            include_bytes!("../../../assets/packs/glass-icons-128/02_versions.png").as_slice()
        }
        "edition_modded" => {
            include_bytes!("../../../assets/packs/glass-icons-128/03_mods.png").as_slice()
        }
        "edition_modpack" => {
            include_bytes!("../../../assets/packs/glass-icons-128/04_modpacks.png").as_slice()
        }
        "edition_server" => {
            include_bytes!("../../../assets/packs/glass-icons-128/13_multiplayer.png").as_slice()
        }
        "edition_survival" => {
            include_bytes!("../../../assets/packs/glass-icons-128/08_worlds.png").as_slice()
        }
        "edition_performance" => {
            include_bytes!("../../../assets/packs/glass-icons-128/20_fps_boost.png").as_slice()
        }
        "grass" => include_bytes!("../../../assets/instance_icons/grass.png").as_slice(),
        "dirt" => include_bytes!("../../../assets/instance_icons/dirt.png").as_slice(),
        "stone" => include_bytes!("../../../assets/instance_icons/stone.png").as_slice(),
        "cobblestone" => {
            include_bytes!("../../../assets/instance_icons/cobblestone.png").as_slice()
        }
        "tnt" => include_bytes!("../../../assets/instance_icons/tnt.png").as_slice(),
        "diamond_ore" => {
            include_bytes!("../../../assets/instance_icons/diamond_ore.png").as_slice()
        }
        "glowstone" => include_bytes!("../../../assets/instance_icons/glowstone.png").as_slice(),
        "crafting" => include_bytes!("../../../assets/instance_icons/crafting.png").as_slice(),
        "bookshelf" => include_bytes!("../../../assets/instance_icons/bookshelf.png").as_slice(),
        "creeper" => include_bytes!("../../../assets/instance_icons/creeper.png").as_slice(),
        "pumpkin" => include_bytes!("../../../assets/instance_icons/pumpkin.png").as_slice(),
        "chest" => include_bytes!("../../../assets/instance_icons/chest.png").as_slice(),
        _ => return None,
    };
    Some(widget::image::Handle::from_bytes(bytes))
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

fn worlds_for(minecraft_dir: &Path) -> Vec<WorldEntry> {
    const CACHE_TTL: Duration = Duration::from_secs(2);
    let saves_dir = minecraft_dir.join("saves");
    if let Ok(cache) = WORLDS_CACHE.lock()
        && let Some((at, worlds)) = cache.get(&saves_dir)
        && at.elapsed() < CACHE_TTL
    {
        return worlds.clone();
    }

    let mut worlds: Vec<WorldEntry> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(&saves_dir) {
        for entry in read_dir.flatten() {
            if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let path = entry.path();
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
        cache.insert(saves_dir, (Instant::now(), worlds.clone()));
    }
    worlds
}

fn format_datetime(time: SystemTime) -> String {
    chrono::DateTime::<chrono::Utc>::from(time)
        .format("%Y-%m-%d %H:%M")
        .to_string()
}

fn get_tab_worlds<'a>(selected: &'a Instance, lang: &'a str) -> Element<'a> {
    let minecraft_dir = selected.get_dot_minecraft_path();
    let saves_dir = minecraft_dir.join("saves");
    let worlds = worlds_for(&minecraft_dir);

    let header = row![
        widget::text(tr(lang, "Worlds", "العوالم"))
            .size(20)
            .shaping(widget::text::Shaping::Advanced),
        widget::text(format!("{} {}", worlds.len(), tr(lang, "found", "موجود")))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        horizontal_space(),
        button_with_icon(
            icons::folder_s(13),
            tr(lang, "Open Saves Folder", "فتح مجلد الحفظ"),
            13,
        )
        .padding([4, 8])
        .on_press(Message::CoreOpenPath(saves_dir.clone())),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if worlds.is_empty() {
        return column![
            header,
            widget::image(IMG_LOGO.clone()).width(112),
            widget::text(tr(lang, "No worlds yet.", "لا عوالم بعد."))
                .size(16)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "Worlds you create in-game will appear here with their icons and last-played dates.",
                "العوالم التي تنشئها داخل اللعبة ستظهر هنا مع أيقوناتها وتواريخ آخر لعب.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(8)
        .padding(10)
        .into();
    }

    let rows: Vec<Element<'static>> = worlds
        .iter()
        .map(|world| {
            let icon: Element<'static> = match &world.icon {
                Some(path) => widget::image(widget::image::Handle::from_path(path.clone()))
                    .width(48)
                    .into(),
                None => widget::image(instance_icon_handle("grass").unwrap())
                    .width(48)
                    .into(),
            };
            row![
                widget::button(
                    row![
                        icon,
                        column![
                            widget::text(world.name.clone())
                                .size(14)
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(format!(
                                "{} {}",
                                tr(lang, "Last played:", "آخر لعب:"),
                                format_datetime(world.modified)
                            ))
                            .size(11)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(2),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding(6)
                .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatExtraDark))
                .on_press(Message::CoreOpenPath(world.path.clone())),
                button_with_icon(
                    icons::floppydisk_s(12),
                    tr(lang, "Backup", "نسخ احتياطي"),
                    12,
                )
                .padding([4, 8])
                .on_press(Message::WorldBackup(world.path.clone())),
            ]
            .spacing(8)
            .into()
        })
        .collect();

    column![
        header,
        widget::scrollable(widget::column(rows).spacing(8).padding(10))
            .height(Length::Fill)
            .width(Length::Fill),
    ]
    .spacing(8)
    .padding(10)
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

    let rows: Vec<Element<'static>> = instances
        .chunks(4)
        .map(|chunk| {
            let mut row = row![].spacing(10);
            for (name, kind) in chunk {
                let icon = instance_icon_handle(
                    instance_icon_id(&Instance::new(name, *kind))
                        .as_deref()
                        .unwrap_or(""),
                )
                .or_else(|| instance_icon_handle(edition_icon_id(*kind)))
                .unwrap_or_else(|| instance_icon_handle("grass").unwrap());
                // Uniform card: fixed width button (hoverable RoundDark),
                // icon seated in an inner tile, name above the kind label.
                row = row.push(
                    widget::button(
                        column![
                            widget::container(widget::image(icon).width(52))
                                .padding(6)
                                .style(|t: &LauncherTheme| {
                                    t.style_container_bg(8.0, Some(Color::SecondDark))
                                }),
                            widget::text(name.to_string())
                                .size(13)
                                .wrapping(widget::text::Wrapping::None)
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(match kind {
                                InstanceKind::Client => {
                                    tr(launcher.config.c_language(), "Client", "عميل")
                                }
                                InstanceKind::Server => {
                                    tr(launcher.config.c_language(), "Server", "سيرفر")
                                }
                            })
                            .shaping(widget::text::Shaping::Advanced)
                            .size(10)
                            .style(tsubtitle),
                        ]
                        .spacing(6)
                        .align_x(Alignment::Center),
                    )
                    .width(132)
                    .padding([14, 12])
                    .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
                    .on_press(MainMenuMessage::InstanceSelected(Instance::new(name, *kind)).into()),
                );
            }
            row.into()
        })
        .collect();

    Some(
        column![
            widget::text(tr(launcher.config.c_language(), "Your instances", "نسخك",))
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::Light))
                .shaping(widget::text::Shaping::Advanced),
            widget::scrollable(widget::column(rows).spacing(10).padding(5))
                .height(Length::Fill)
                .width(Length::Fill),
        ]
        .spacing(8)
        .into(),
    )
}

fn get_command_palette(query: &str, selected: Option<&Instance>, lang: &str) -> Element<'static> {
    // (english search key, arabic label, message)
    let mut commands: Vec<(&'static str, &'static str, Message)> = vec![
        (
            "Play",
            "العب",
            MainMenuMessage::ChangeTab(LaunchTab::Buttons).into(),
        ),
        (
            "Edit instance",
            "تعديل النسخة",
            MainMenuMessage::ChangeTab(LaunchTab::Edit).into(),
        ),
        (
            "Logs",
            "السجلات",
            MainMenuMessage::ChangeTab(LaunchTab::Log).into(),
        ),
        (
            "Files",
            "الملفات",
            MainMenuMessage::ChangeTab(LaunchTab::Files).into(),
        ),
        (
            "Screenshots",
            "اللقطات",
            MainMenuMessage::ChangeTab(LaunchTab::Screenshots).into(),
        ),
        (
            "Worlds",
            "العوالم",
            MainMenuMessage::ChangeTab(LaunchTab::Worlds).into(),
        ),
        ("Mods", "المودات", ManageModsMessage::Open.into()),
        (
            "New instance",
            "نسخة جديدة",
            CreateInstanceMessage::ScreenOpen(InstanceKind::Client).into(),
        ),
        (
            "Settings",
            "الإعدادات",
            LauncherSettingsMessage::Open(LauncherSettingsTab::default()).into(),
        ),
    ];
    if let Some(selected) = selected {
        commands.push((
            "Open instance folder",
            "فتح مجلد النسخة",
            Message::CoreOpenPath(selected.get_dot_minecraft_path()),
        ));
    }

    let query_lower = query.trim().to_lowercase();
    let buttons: Vec<Element<'static>> = commands
        .into_iter()
        .filter(|(en, ar, _)| en.to_lowercase().contains(&query_lower) || ar.contains(query.trim()))
        .take(8)
        .map(|(en, ar, msg)| {
            ctx_button_icon(icons::play_s(12), tr(lang, en, ar))
                .on_press(Message::Multiple(vec![
                    msg,
                    MainMenuMessage::Modal(None).into(),
                ]))
                .into()
        })
        .collect();

    let list: Element<'static> = if buttons.is_empty() {
        widget::text(tr(lang, "No matching commands", "لا أوامر مطابقة"))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced)
            .into()
    } else {
        widget::column(buttons).spacing(2).into()
    };

    widget::container(
        column![
            widget::text_input(tr(lang, "Type a command...", "اكتب أمرًا..."), query)
                .on_input(|s| MainMenuMessage::Modal(Some(LaunchModal::CommandPalette(s))).into())
                .size(14)
                .padding([6, 10]),
            list,
            widget::text(tr(
                lang,
                "Tip: filter by typing, e.g. \"logs\" or \"files\".",
                "تلميح: صفِّ بالكتابة، مثال «logs» أو «files».",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(6)
        .padding(10)
        .width(420),
    )
    .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark))
    .into()
}

/// Current directory shown in the in-launcher Files tab, per instance dir.
pub(crate) static FILES_CURRENT_DIR: LazyLock<Mutex<HashMap<PathBuf, PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn files_navigate(instance_dir: PathBuf, target: PathBuf) {
    if let Ok(mut map) = FILES_CURRENT_DIR.lock() {
        map.insert(instance_dir, target);
    }
}

fn files_current_dir(instance_dir: &Path, minecraft_dir: &Path) -> PathBuf {
    FILES_CURRENT_DIR
        .lock()
        .ok()
        .and_then(|map| map.get(instance_dir).cloned())
        .filter(|path| path.exists())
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

    let header = row![
        widget::text(tr(lang, "Screenshots", "اللقطات"))
            .size(20)
            .shaping(widget::text::Shaping::Advanced),
        widget::text(format!("{} {}", shots.len(), tr(lang, "found", "موجود")))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        horizontal_space(),
        button_with_icon(
            icons::folder_s(13),
            tr(lang, "Open Folder", "فتح المجلد"),
            13,
        )
        .padding([4, 8])
        .on_press(Message::CoreOpenPath(dir.clone())),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if shots.is_empty() {
        return column![
            header,
            widget::image(IMG_LOGO.clone()).width(112),
            widget::text(tr(lang, "No screenshots yet.", "لا لقطات بعد."))
                .size(16)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "Screenshots you take in-game (F2) will appear here.",
                "اللقطات التي تلتقطها داخل اللعبة (F2) ستظهر هنا.",
            ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "Use \"Open Folder\" to view them in your file manager, or click a screenshot to open it.",
                "استخدم «فتح المجلد» لعرضها في مدير الملفات، أو انقر لقطة لفتحها.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(8)
        .padding(10)
        .into();
    }

    let rows: Vec<Element<'static>> = shots
        .chunks(3)
        .map(|chunk| {
            let mut row = row![].spacing(10);
            for (path, modified) in chunk {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("screenshot")
                    .to_owned();
                row = row.push(
                    column![
                        widget::button(
                            widget::image(widget::image::Handle::from_path(path.clone()))
                                .width(150),
                        )
                        .padding(0)
                        .style(|t: &LauncherTheme, s| {
                            t.style_button(s, StyleButton::FlatExtraDark)
                        })
                        .on_press(Message::CoreOpenPath(path.clone())),
                        widget::text(name)
                            .size(10)
                            .wrapping(widget::text::Wrapping::None),
                        row![
                            widget::text(format_datetime(*modified))
                                .size(9)
                                .style(tsubtitle),
                            widget::button(
                                widget::text(tr(lang, "Delete", "حذف"))
                                    .size(10)
                                    .shaping(widget::text::Shaping::Advanced),
                            )
                            .padding([2, 6])
                            .on_press(Message::DeleteScreenshot(path.clone())),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    ]
                    .spacing(3),
                );
            }
            row.into()
        })
        .collect();

    column![
        header,
        widget::scrollable(widget::column(rows).spacing(10).padding(10))
            .height(Length::Fill)
            .width(Length::Fill),
    ]
    .spacing(8)
    .padding(10)
    .into()
}

fn get_tab_files<'a>(selected: &'a Instance, lang: &'a str) -> Element<'a> {
    let minecraft_dir = selected.get_dot_minecraft_path();
    let instance_dir = selected.get_instance_path();
    let current = files_current_dir(&instance_dir, &minecraft_dir);
    let entries = files_list(&current);

    let mut content = column![
        row![
            widget::text(tr(lang, "Files", "الملفات"))
                .size(20)
                .shaping(widget::text::Shaping::Advanced),
            horizontal_space(),
            button_with_icon(
                icons::folder_s(13),
                tr(lang, "Open in File Manager", "فتح في مدير الملفات"),
                13,
            )
                .padding([4, 8])
                .on_press(Message::CoreOpenPath(current.clone())),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        widget::text(current.display().to_string())
            .size(11)
            .style(tsubtitle)
            .font(FONT_MONO)
            .wrapping(widget::text::Wrapping::None),
        widget::text(tr(
            lang,
            "Browse this instance's files inside DragonLauncher. Click a folder to open it here; click a file to open it externally.",
            "تصفح ملفات هذه النسخة داخل DragonLauncher. انقر مجلدًا لفتحه هنا؛ وانقر ملفًا لفتحه خارجيًا.",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
    ]
    .spacing(8);

    if current != minecraft_dir {
        let parent = current
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| minecraft_dir.clone());
        content = content.push(
            row![
                button_with_icon(icons::back_s(12), tr(lang, "Up", "أعلى"), 13)
                    .padding([4, 8])
                    .on_press(Message::FilesNavigate(parent)),
                button_with_icon(icons::folder_s(12), ".minecraft", 13)
                    .padding([4, 8])
                    .on_press(Message::FilesNavigate(minecraft_dir.clone())),
            ]
            .spacing(8),
        );
    }

    if entries.is_empty() {
        content = content.push(
            widget::text(tr(lang, "This folder is empty.", "هذا المجلد فارغ."))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
        );
    }

    let rows: Vec<Element<'static>> = entries
        .iter()
        .map(|(path, is_dir, size)| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_owned();
            let icon = if *is_dir {
                icons::folder_s(13)
            } else {
                icons::file_s(13)
            };
            // NOTE: owned `name` String on purpose — button_with_icon would
            // borrow it, but these rows are collected into 'static elements.
            let entry_button = widget::button(
                row![
                    icon,
                    widget::text(name)
                        .size(13)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .align_y(Alignment::Center)
                .spacing(8),
            )
            .padding([6, 12])
            .width(Length::Fill)
            .on_press(if *is_dir {
                Message::FilesNavigate(path.clone())
            } else {
                Message::CoreOpenPath(path.clone())
            });
            row![
                entry_button,
                widget::text(if *is_dir {
                    tr(lang, "Folder", "مجلد").to_owned()
                } else {
                    format!("{} KB", size / 1024)
                })
                .size(11)
                .style(tsubtitle),
            ]
            .spacing(8)
            .into()
        })
        .collect();

    content
        .push(
            widget::scrollable(widget::column(rows).spacing(4))
                .height(Length::Fill)
                .width(Length::Fill),
        )
        .padding(10)
        .spacing(8)
        .into()
}

fn get_no_logs_message<'a>(lang: &str) -> Column<'a> {
    column![
        widget::text(tr(lang, "No logs found", "لا سجلات موجودة"))
            .style(|t: &LauncherTheme| t.style_text(Color::Mid))
            .shaping(widget::text::Shaping::Advanced)
    ]
    // WARN: non x86_64
    .push_maybe(cfg!(not(target_arch = "x86_64")).then_some(widget::text(tr(
        lang,
        "This version is experimental.",
        "هذه النسخة تجريبية.",
    ))))
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(10)
    .spacing(10)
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

    // Brand row: logo + name in `Light`, version in the `Mid` accent;
    // the byline/subtext sits muted underneath via `tsubtitle`.
    column![
        row![
            horizontal_space(),
            widget::image(IMG_LOGO.clone()).height(28),
            widget::Space::with_width(6),
            widget::text("DragonLauncher")
                .size(12)
                .style(|t: &LauncherTheme| t.style_text(Color::Light)),
            widget::text(format!("v{LAUNCHER_VERSION_NAME}"))
                .size(12)
                .style(|t: &LauncherTheme| t.style_text(Color::Mid)),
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
            icons::new_s(13),
            widget::text(tr(lang, "New Instance", "نسخة جديدة"))
                .size(14)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .spacing(8),
    )
    .padding([4, 10])
    .style(move |n, status| n.style_button(status, StyleButton::RoundDark))
    .on_press(Message::CreateInstance(CreateInstanceMessage::ScreenOpen(
        InstanceKind::Client,
    )))
    .width(Length::Fill)
}
