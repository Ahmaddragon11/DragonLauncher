use iced::{
    Alignment, Length,
    widget::{self, column, horizontal_space, row},
};
use ql_mod_manager::store::StoreBackendType;

use crate::{
    config::ModLibraryFolder,
    icons,
    menu_renderer::{
        Element, FONT_MONO, ar_count, back_to_launch_screen, button_with_icon, tr, tsubtitle,
        view_info_message_lang,
    },
    state::{
        ImageState, Message,
        mods_library::{
            GlobalModEntry, LibraryFolderFilter, MenuModsLibrary, ModsLibraryMessage,
        },
    },
    stylesheet::{color::Color, styles::LauncherTheme},
};

impl MenuModsLibrary {
    pub fn view<'a>(
        &'a self,
        images: &'a ImageState,
        folders: &'a [ModLibraryFolder],
        tick_timer: usize,
    ) -> Element<'a> {
        let lang = &self.ui_lang;
        let is_ar = lang == "ar";
        let filtered = self.filtered_mods(folders);

        let top_bar = widget::container(
            row![
                button_with_icon(icons::back_s(13), tr(lang, "Back", "رجوع"), 13)
                    .padding([8, 14])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(back_to_launch_screen(None)),
                column![
                    widget::text(tr(lang, "Global Mods Library", "مكتبة المودات الشاملة"))
                        .size(18)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Browse every downloaded mod across all instances, organize in folders, and copy to other instances.",
                        "استعرض كل المودات المحمّلة في جميع نسخك، رتّبها في مجلدات، وانقلها بسهولة إلى أي نسخة.",
                    ))
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(2)
                .width(Length::Fill),
                button_with_icon(icons::refresh_s(12), tr(lang, "Refresh", "تحديث"), 12)
                    .padding([7, 13])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::ModsLibrary(ModsLibraryMessage::Refresh)),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark))
        .padding([10, 16]);

        let folder_sidebar = self.view_folders_sidebar(folders, lang);
        let main_pane = self.view_main_pane(images, folders, &filtered, tick_timer, is_ar, lang);

        let body = if is_ar {
            row![main_pane, folder_sidebar].height(Length::Fill)
        } else {
            row![folder_sidebar, main_pane].height(Length::Fill)
        };

        column![top_bar, body]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_folders_sidebar<'a>(
        &'a self,
        folders: &'a [ModLibraryFolder],
        lang: &str,
    ) -> Element<'a> {
        let all_active = self.folder_filter == LibraryFolderFilter::All;
        let uncat_active = self.folder_filter == LibraryFolderFilter::Uncategorized;

        let mut list = column![
            widget::text(tr(lang, "FOLDERS", "المجلدات"))
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            widget::button(
                row![
                    icons::folder_s(13),
                    widget::text(tr(lang, "All Mods", "كل المودات"))
                        .size(13)
                        .width(Length::Fill)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(self.mods.len().to_string())
                        .size(11)
                        .font(FONT_MONO)
                        .style(tsubtitle),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, all_active))
            .on_press(Message::ModsLibrary(ModsLibraryMessage::SelectFolder(None))),
            widget::button(
                row![
                    icons::file_jar_s(13),
                    widget::text(tr(lang, "Uncategorized", "غير مصنّف"))
                        .size(13)
                        .width(Length::Fill)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, uncat_active))
            .on_press(Message::ModsLibrary(ModsLibraryMessage::SelectUncategorized)),
        ]
        .spacing(6);

        for folder in folders {
            let active = self.folder_filter == LibraryFolderFilter::Folder(folder.id.clone());
            let fid = folder.id.clone();
            let fid_del = folder.id.clone();
            let count = folder.mod_keys.len();

            list = list.push(
                row![
                    widget::button(
                        row![
                            icons::folder_s(12),
                            widget::text(&folder.name)
                                .size(13)
                                .width(Length::Fill)
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(count.to_string())
                                .size(11)
                                .font(FONT_MONO)
                                .style(tsubtitle),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([8, 10])
                    .style(move |t: &LauncherTheme, s| t.style_button_pill(s, active))
                    .on_press(Message::ModsLibrary(ModsLibraryMessage::SelectFolder(Some(
                        fid
                    )))),
                    widget::button(icons::bin_s(11))
                        .padding([7, 8])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(Message::ModsLibrary(ModsLibraryMessage::DeleteFolder(
                            fid_del
                        ))),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
        }

        let create_folder_box = widget::container(
            column![
                widget::text(tr(lang, "New Folder", "مجلد جديد"))
                    .size(12)
                    .style(|t: &LauncherTheme| t.style_text(Color::Light))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text_input(
                    tr(lang, "e.g. Performance, Shaders...", "مثال: الأداء، الشيدرز..."),
                    &self.new_folder_name,
                )
                .size(12)
                .padding([7, 10])
                .on_input(|s| Message::ModsLibrary(ModsLibraryMessage::NewFolderInput(s)))
                .on_submit(Message::ModsLibrary(ModsLibraryMessage::CreateFolder)),
                button_with_icon(icons::new_s(11), tr(lang, "Create Folder", "إنشاء مجلد"), 12)
                    .width(Length::Fill)
                    .padding([7, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::ModsLibrary(ModsLibraryMessage::CreateFolder)),
            ]
            .spacing(7),
        )
        .padding(10)
        .width(Length::Fill)
        .style(LauncherTheme::style_card_inner);

        widget::scrollable(
            column![list, widget::Space::with_height(10), create_folder_box]
                .spacing(8)
                .padding(14),
        )
        .width(245)
        .height(Length::Fill)
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .into()
    }

    fn view_main_pane<'a>(
        &'a self,
        images: &'a ImageState,
        folders: &'a [ModLibraryFolder],
        filtered: &[&'a GlobalModEntry],
        tick_timer: usize,
        is_ar: bool,
        lang: &'a str,
    ) -> Element<'a> {
        let info_slot: Element<'a> = self
            .info_message
            .as_ref()
            .map(|m| {
                widget::container(view_info_message_lang(
                    m,
                    Message::ModsLibrary(ModsLibraryMessage::DismissInfo),
                    lang,
                ))
                .padding([6, 16])
                .into()
            })
            .unwrap_or_else(|| widget::Space::with_height(0).into());

        let count_text = if is_ar {
            ar_count(
                filtered.len(),
                "لا توجد مودات",
                "مود واحد",
                "مودان",
                "مودات",
                "مود",
            )
        } else {
            format!("{} mod(s)", filtered.len())
        };

        let toolbar = widget::container(
            row![
                widget::text_input(
                    tr(
                        lang,
                        "Search by mod name, version, or instance...",
                        "ابحث باسم المود أو الإصدار أو النسخة...",
                    ),
                    &self.search,
                )
                .size(13)
                .padding([8, 12])
                .width(Length::Fill)
                .on_input(|s| Message::ModsLibrary(ModsLibraryMessage::SearchInput(s))),
                widget::container(
                    widget::text(count_text)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([6, 11])
                .style(LauncherTheme::style_badge),
                widget::button(
                    widget::text(tr(lang, "Select All", "تحديد الكل"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([7, 12])
                .style(LauncherTheme::style_button_glass)
                .on_press(Message::ModsLibrary(ModsLibraryMessage::SelectAllVisible)),
            ]
            .push_maybe((!self.selected_mods.is_empty()).then(|| {
                widget::button(
                    widget::text(tr(lang, "Clear", "إلغاء التحديد"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([7, 12])
                .style(LauncherTheme::style_button_glass)
                .on_press(Message::ModsLibrary(ModsLibraryMessage::ClearSelection))
            }))
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([12, 16]);

        let list_content: Element<'a> = if self.loading {
            let dots = ".".repeat((tick_timer % 3) + 1);
            let txt = if is_ar {
                format!("جارٍ فحص المودات عبر جميع نسخك{dots}")
            } else {
                format!("Scanning mods across all instances{dots}")
            };
            widget::container(
                widget::text(txt)
                    .size(15)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding(32)
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .into()
        } else if filtered.is_empty() {
            widget::container(
                widget::container(
                    column![
                        widget::text(tr(
                            lang,
                            "No mods found in this view.",
                            "لا توجد مودات في هذا القسم.",
                        ))
                        .size(16)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                        widget::text(tr(
                            lang,
                            "Install mods into any instance and they will automatically appear here for easy reuse.",
                            "عند تثبيت أي مود في أي نسخة سيظهر هنا تلقائيًا لتتمكن من تنظيمه ونقله لأي نسخة أخرى.",
                        ))
                        .size(12)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(8)
                    .align_x(Alignment::Center),
                )
                .padding(28)
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .style(LauncherTheme::style_card),
            )
            .padding([8, 16])
            .into()
        } else {
            widget::scrollable(
                widget::column(filtered.iter().map(|entry| {
                    self.view_mod_row(entry, images, folders, is_ar, lang)
                }))
                .spacing(8)
                .padding([4, 16]),
            )
            .height(Length::Fill)
            .width(Length::Fill)
            .style(LauncherTheme::style_scrollable_flat_dark)
            .into()
        };

        let selection_bar: Element<'a> = if self.selected_mods.is_empty() {
            widget::Space::with_height(0).into()
        } else {
            self.view_action_drawer(folders, is_ar, lang)
        };

        column![info_slot, toolbar, list_content, selection_bar]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_mod_row<'a>(
        &'a self,
        entry: &'a GlobalModEntry,
        images: &'a ImageState,
        folders: &'a [ModLibraryFolder],
        is_ar: bool,
        lang: &str,
    ) -> Element<'a> {
        let is_selected = self.selected_mods.contains(&entry.key);
        let key_toggle = entry.key.clone();

        let icon_el: Element<'a> = if let Some(url) = entry.icon_url.as_deref() {
            images.view(Some(url), Some(42.0), Some(42.0))
        } else {
            icons::file_jar_s(22)
                .style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                })
                .into()
        };
        let icon_box = widget::container(icon_el)
            .width(48)
            .height(48)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let source_badge: Element<'a> = match entry.source {
            Some(StoreBackendType::Curseforge) => {
                widget::container(widget::text("CurseForge").size(10))
                    .padding([2, 7])
                    .style(LauncherTheme::style_badge_amber)
                    .into()
            }
            Some(StoreBackendType::Modrinth) => widget::container(widget::text("Modrinth").size(10))
                .padding([2, 7])
                .style(LauncherTheme::style_badge_green)
                .into(),
            None => widget::container(
                widget::text(tr(lang, "Local", "محلي"))
                    .size(10)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([2, 7])
            .style(LauncherTheme::style_badge)
            .into(),
        };

        let inst_count = entry.instances.len();
        let inst_count_label = if is_ar {
            ar_count(
                inst_count,
                "0 نسخ",
                "في نسخة واحدة",
                "في نسختين",
                "نسخ",
                "نسخة",
            )
        } else if inst_count == 1 {
            "1 instance".to_owned()
        } else {
            format!("{inst_count} instances")
        };

        let versions_str = entry.versions.iter().take(3).cloned().collect::<Vec<_>>().join(" • ");

        let instance_chips = widget::row(entry.instances.iter().take(6).map(|inst| {
            let chip_label = format!("{} ({})", inst.instance_name, inst.mc_version);
            widget::container(
                widget::text(chip_label)
                    .size(10)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([2, 7])
            .style(LauncherTheme::style_card_inner)
            .into()
        }))
        .spacing(5)
        .wrap();

        let member_folders: Vec<&str> = folders
            .iter()
            .filter(|f| f.mod_keys.iter().any(|k| k == &entry.key))
            .map(|f| f.name.as_str())
            .collect();

        let folder_badges: Option<Element<'a>> = (!member_folders.is_empty()).then(|| {
            widget::row(member_folders.into_iter().map(|fname| {
                widget::container(
                    widget::text(fname)
                        .size(10)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([2, 7])
                .style(LauncherTheme::style_badge_violet)
                .into()
            }))
            .spacing(5)
            .wrap()
            .into()
        });

        let details_col = column![
            row![
                widget::text(&entry.name)
                    .size(15)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                source_badge,
                widget::container(
                    widget::text(inst_count_label)
                        .size(10)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([2, 8])
                .style(LauncherTheme::style_badge),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .wrap(),
            widget::text(if versions_str.is_empty() {
                tr(lang, "Version unknown", "إصدار غير معروف").to_owned()
            } else if is_ar {
                format!("الإصدارات: {versions_str}")
            } else {
                format!("Versions: {versions_str}")
            })
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            instance_chips,
        ]
        .push_maybe(folder_badges)
        .spacing(5)
        .width(Length::Fill);

        widget::container(
            row![
                widget::checkbox("", is_selected)
                    .size(16)
                    .on_toggle(move |_| Message::ModsLibrary(
                        ModsLibraryMessage::ToggleSelectMod(key_toggle.clone())
                    )),
                icon_box,
                details_col,
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .padding([11, 14])
        .width(Length::Fill)
        .style(move |t: &LauncherTheme| {
            if is_selected {
                t.style_card_accent()
            } else {
                t.style_card()
            }
        })
        .into()
    }

    fn view_action_drawer<'a>(
        &'a self,
        folders: &'a [ModLibraryFolder],
        is_ar: bool,
        lang: &str,
    ) -> Element<'a> {
        let sel_count = self.selected_mods.len();
        let header_label = if is_ar {
            format!(
                "تم تحديد {} — اختر مجلدًا للتنظيم أو النسخ الوجهة لنقلها:",
                ar_count(sel_count, "0", "مود واحد", "مودان", "مودات", "مود")
            )
        } else {
            format!("Selected {sel_count} mod(s) — organize in a folder or copy to target instances:")
        };

        let folder_actions: Option<Element<'a>> = (!folders.is_empty()).then(|| {
            let mut r = row![
                widget::text(tr(lang, "Add to folder:", "إضافة إلى مجلد:"))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            for folder in folders {
                let fid = folder.id.clone();
                r = r.push(
                    widget::button(
                        widget::text(&folder.name)
                            .size(11)
                            .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([4, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::ModsLibrary(
                        ModsLibraryMessage::AssignSelectedToFolder(fid),
                    )),
                );
            }

            if let LibraryFolderFilter::Folder(active_id) = &self.folder_filter {
                r = r.push(
                    widget::button(
                        widget::text(tr(lang, "Remove from this folder", "إزالة من هذا المجلد"))
                            .size(11)
                            .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([4, 10])
                    .style(LauncherTheme::style_button_danger)
                    .on_press(Message::ModsLibrary(
                        ModsLibraryMessage::RemoveSelectedFromFolder(active_id.clone()),
                    )),
                );
            }
            r.wrap().into()
        });

        let target_chips = widget::row(self.all_instances.iter().map(|inst| {
            let active = self.target_instances.contains(&inst.name);
            let name = inst.name.clone();
            let label = format!("{} ({} • {})", inst.name, inst.mc_version, inst.loader);
            widget::button(
                widget::text(label)
                    .size(11)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([5, 10])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, active))
            .on_press(Message::ModsLibrary(
                ModsLibraryMessage::ToggleTargetInstance(name),
            ))
            .into()
        }))
        .spacing(6)
        .wrap();

        let can_copy = !self.is_copying && !self.target_instances.is_empty();
        let copy_label = if self.is_copying {
            tr(lang, "Copying...", "جارٍ النسخ...")
        } else {
            tr(lang, "Copy to Selected Instances", "نقل المودات للنسخ المحددة")
        };

        widget::container(
            widget::container(
                column![
                    row![
                        widget::text(header_label)
                            .size(13)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                        horizontal_space(),
                        button_with_icon(icons::download_s(12), copy_label, 12)
                            .padding([7, 16])
                            .style(LauncherTheme::style_button_primary)
                            .on_press_maybe(can_copy.then_some(Message::ModsLibrary(
                                ModsLibraryMessage::CopySelectedToInstances
                            ))),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                ]
                .push_maybe(folder_actions)
                .push(
                    column![
                        widget::text(tr(lang, "Target instances:", "النسخ المستهدفة:"))
                            .size(11)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        target_chips,
                    ]
                    .spacing(5),
                )
                .spacing(10),
            )
            .padding([12, 16])
            .width(Length::Fill)
            .style(LauncherTheme::style_card_accent),
        )
        .padding([8, 16])
        .into()
    }
}
