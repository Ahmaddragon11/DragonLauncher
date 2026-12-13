use std::collections::HashSet;

use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_mod_manager::store::SelectedMod;

use crate::{
    icons,
    menu_renderer::{
        Element, back_button_lang, button_with_icon, progress_card, tr, tsubtitle,
    },
    state::{
        EditPresetsMessage, ManageModsMessage, MenuEditPresets, MenuRecommendedMods, Message,
        ModListEntry, RecommendedModMessage, SelectedState,
    },
    stylesheet::{color::Color, styles::LauncherTheme},
};

impl MenuEditPresets {
    pub fn view(&'_ self, tick_timer: usize) -> Element<'_> {
        let lang = &self.ui_lang;
        if let Some(progress) = &self.progress {
            return progress_card(
                tr(lang, "Installing Mod Collection", "جارٍ تثبيت مجموعة المودات").to_owned(),
                tr(
                    lang,
                    "Downloading compatible versions of every mod in this collection for your instance...",
                    "جارٍ تنزيل الإصدارات المتوافقة لكل مود في هذه المجموعة لنسختك...",
                ),
                vec![(
                    tr(lang, "Collection progress", "تقدم التثبيت").to_owned(),
                    progress.view().into(),
                )],
                tick_timer,
                None,
            );
        }

        if self.is_building {
            return progress_card(
                tr(lang, "Building Mod Collection", "جارٍ تجهيز مجموعة المودات").to_owned(),
                tr(
                    lang,
                    "Packaging selected mods and configurations...",
                    "جارٍ تجميع المودات والإعدادات المحددة...",
                ),
                vec![(
                    String::new(),
                    widget::progress_bar(0.0..=1.0, LauncherTheme::pulse_wave(tick_timer))
                        .height(10)
                        .into(),
                )],
                tick_timer,
                None,
            );
        }

        let selected_count = self.selected_mods.len();
        let can_save = selected_count > 0;

        let left_panel = widget::scrollable(
            column![
                back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
                widget::text(tr(lang, "Mod Collections & Presets", "مجموعات المودات الجاهزة"))
                    .size(20)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Bundle mods from this instance into a reusable collection you can install on any other Minecraft version or instance in one click.",
                    "اجمع المودات من هذه النسخة في مجموعة جاهزة يمكنك تركيبها على أي نسخة أو إصدار ماين كرافت آخر بضغطة زر واحدة.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::container(
                    column![
                        widget::text(tr(lang, "Collection Name", "اسم المجموعة"))
                            .size(13)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text_input(
                            tr(lang, "e.g. Performance Essentials", "مثال: حزمة الأداء"),
                            &self.collection_name,
                        )
                        .size(13)
                        .padding([8, 12])
                        .on_input(|s| EditPresetsMessage::CollectionNameInput(s).into()),
                        widget::checkbox(
                            tr(
                                lang,
                                "Include mod configs (config folder)",
                                "تضمين إعدادات المودات (مجلد config)",
                            ),
                            self.include_config,
                        )
                        .text_shaping(widget::text::Shaping::Advanced)
                        .size(14)
                        .text_size(13)
                        .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::Light)))
                        .on_toggle(|t| EditPresetsMessage::ToggleIncludeConfig(t).into()),
                        button_with_icon(
                            icons::floppydisk_s(13),
                            tr(lang, "Save to My Collections", "حفظ في مجموعاتي"),
                            13,
                        )
                        .padding([9, 14])
                        .width(Length::Fill)
                        .style(LauncherTheme::style_button_primary)
                        .on_press_maybe(
                            can_save.then_some(EditPresetsMessage::SaveToCollection.into())
                        ),
                        button_with_icon(
                            icons::upload_s(13),
                            tr(lang, "Export as .qmp File...", "تصدير كملف .qmp..."),
                            13,
                        )
                        .padding([8, 14])
                        .width(Length::Fill)
                        .style(LauncherTheme::style_button_glass)
                        .on_press_maybe(
                            can_save.then_some(EditPresetsMessage::BuildYourOwn.into())
                        ),
                    ]
                    .spacing(10),
                )
                .padding(14)
                .width(Length::Fill)
                .style(LauncherTheme::style_card_accent),
            ]
            .padding(14)
            .spacing(12),
        )
        .width(320)
        .height(Length::Fill)
        .style(LauncherTheme::style_scrollable_flat_dark);

        let main_panel = widget::container(
            column![
                row![
                    widget::text(if lang == "ar" {
                        format!("المودات المحددة ({selected_count})")
                    } else {
                        format!("Selected mods ({selected_count})")
                    })
                    .size(15)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                    widget::horizontal_space(),
                    widget::button(
                        widget::text(if let SelectedState::All = self.selected_state {
                            tr(lang, "Unselect All", "إلغاء تحديد الكل")
                        } else {
                            tr(lang, "Select All", "تحديد الكل")
                        })
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([6, 12])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(EditPresetsMessage::SelectAll.into())
                ]
                .align_y(Alignment::Center)
                .padding(iced::Padding::new(14.0).bottom(4.0)),
                widget::scrollable(self.get_mods_list(&self.selected_mods).padding(14))
                    .style(|t: &LauncherTheme, s| t.style_scrollable_flat_extra_dark(s))
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .spacing(6),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark));

        let p_main = if lang == "ar" {
            row![main_panel, left_panel]
        } else {
            row![left_panel, main_panel]
        };

        if self.drag_and_drop_hovered {
            widget::stack!(
                p_main,
                widget::center(widget::button(
                    widget::text(tr(
                        lang,
                        "Drag and drop mod files to add them",
                        "اسحب ملفات المودات وأفلتها هنا لإضافتها"
                    ))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced)
                ))
            )
            .into()
        } else {
            p_main.into()
        }
    }

    fn get_mods_list<'a>(
        &'a self,
        selected_mods: &'a HashSet<SelectedMod>,
    ) -> widget::Column<'a, Message, LauncherTheme, iced::Renderer> {
        let lang = &self.ui_lang;
        widget::column(self.sorted_mods_list.iter().map(|entry| {
            if entry.is_manually_installed() {
                widget::checkbox(entry.name(), selected_mods.contains(&entry.clone().into()))
                    .text_shaping(widget::text::Shaping::Advanced)
                    .on_toggle(move |t| match entry {
                        ModListEntry::Downloaded { id, config } => {
                            EditPresetsMessage::ToggleCheckbox(config.name.clone(), id.clone(), t)
                                .into()
                        }
                        ModListEntry::Local(l) => {
                            EditPresetsMessage::ToggleCheckboxLocal(l.clone(), t).into()
                        }
                    })
                    .into()
            } else {
                let label = if lang == "ar" {
                    format!(" - (تبعية) {}", entry.name())
                } else {
                    format!(" - (DEPENDENCY) {}", entry.name())
                };
                widget::text(label)
                    .shaping(widget::text::Shaping::Advanced)
                    .into()
            }
        }))
        .spacing(5)
    }
}

impl MenuRecommendedMods {
    pub fn view(&'_ self) -> Element<'_> {
        // `ui_lang` is stored on every variant.
        let lang: &str = match self {
            MenuRecommendedMods::Loading { ui_lang, .. }
            | MenuRecommendedMods::Loaded { ui_lang, .. }
            | MenuRecommendedMods::InstallALoader { ui_lang }
            | MenuRecommendedMods::NotSupported { ui_lang } => ui_lang,
        };
        let back_button = back_button_lang(lang).on_press(ManageModsMessage::Open.into());

        match self {
            MenuRecommendedMods::Loading { progress, .. } => progress.view().padding(10).into(),
            MenuRecommendedMods::InstallALoader { .. } => {
                column![
                    back_button,
                    widget::text(tr(
                        lang,
                        "Install a mod loader (like Fabric/Forge/NeoForge/Quilt/etc, whichever is compatible)",
                        "ثبّت محمّل مودات (مثل Fabric/Forge/NeoForge/Quilt/إلخ، أيّها كان متوافقًا)"
                    ))
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "You need one before you can install mods",
                        "تحتاج إلى واحد قبل أن تتمكن من تثبيت المودات"
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                ].padding(10).spacing(5).into()
            }
            MenuRecommendedMods::NotSupported { .. } => {
                column![
                    back_button,
                    widget::text(tr(
                        lang,
                        "No recommended mods found :)",
                        "لا توجد مودات موصى بها :)"
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                ].padding(10).spacing(5).into()
            }
            MenuRecommendedMods::Loaded { mods, filters, .. } => {
                let content = column![
                    row![
                        back_button,
                        button_with_icon(
                            icons::download(),
                            tr(lang, "Download Recommended Mods", "تنزيل المودات الموصى بها"),
                            16
                        )
                            .on_press(RecommendedModMessage::Download.into()),
                    ].spacing(10),
                    row![widget::text(tr(lang, "Filter:", "التصفية:"))
                        .shaping(widget::text::Shaping::Advanced)]
                        .extend(ql_mod_manager::store::recommended::Category::ALL.iter().map(|n| {
                            widget::checkbox(n.to_string(), filters.contains(n))
                                .size(14)
                                .on_toggle(|t| RecommendedModMessage::ToggleFilter(*n, t).into()).into()
                        }))
                        .align_y(Alignment::Center)
                        .spacing(5),
                    widget::horizontal_rule(1),
                    mods_list(mods, filters),
                    widget::text(tr(
                        lang,
                        "Credit to Void98 (https://github.com/void90user) for many of these :D",
                        "فضل Void98 (https://github.com/void90user) لكثير من هذه المودات :D"
                    )).size(12).style(tsubtitle).shaping(widget::text::Shaping::Advanced)
                ].padding(10).spacing(10);

                widget::scrollable(content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(|t: &LauncherTheme, status| t.style_scrollable_flat_dark(status))
                    .into()
            }
        }
    }
}

fn mods_list(
    mods: &[(bool, ql_mod_manager::store::RecommendedMod)],
    filters: &HashSet<ql_mod_manager::store::recommended::Category>,
) -> widget::Column<'static, Message, LauncherTheme> {
    widget::column(mods.chunks(2).enumerate().map(|(i, chunks)| {
        widget::row(
            chunks
                .iter()
                .enumerate()
                .filter(|n| filters.contains(&n.1.1.category))
                .map(|(j, (enabled, m))| {
                    let idx = (i * 2) + j;
                    widget::mouse_area(
                        row![
                            widget::checkbox("", *enabled)
                                .spacing(0)
                                .on_toggle(move |t| RecommendedModMessage::Toggle(idx, t).into()),
                            column![
                                widget::text!("{} ({})", m.name, m.category).size(14),
                                widget::text(m.description)
                                    .shaping(widget::text::Shaping::Advanced)
                                    .style(tsubtitle)
                                    .size(12)
                            ]
                            .spacing(2)
                        ]
                        .width(Length::FillPortion(1))
                        .spacing(5),
                    )
                    .on_press(RecommendedModMessage::Toggle(idx, !*enabled).into())
                    .into()
                }),
        )
        .into()
    }))
    .spacing(10)
}
