use iced::{
    Alignment, Length,
    widget::{self, column, row},
};

use crate::{
    config::sidebar::{FolderId, SidebarConfig},
    icons,
    menu_renderer::{
        Element, back_button_lang, back_to_launch_screen, button_with_icon, progress_card, tr,
        tsubtitle,
    },
    state::{DuplicateInstanceMessage, MenuDuplicateInstance},
    stylesheet::{color::Color, styles::LauncherTheme},
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct FolderChoice {
    id: Option<FolderId>,
    label: String,
}

impl std::fmt::Display for FolderChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

impl MenuDuplicateInstance {
    pub fn view<'a>(
        &'a self,
        existing_instances: Option<&'a [String]>,
        sidebar: Option<&'a SidebarConfig>,
        tick_timer: usize,
    ) -> Element<'a> {
        let lang = &self.ui_lang;

        if self.is_copying {
            let title = if lang == "ar" {
                format!("جارٍ نسخ «{}»", self.source.get_name())
            } else {
                format!("Duplicating \"{}\"", self.source.get_name())
            };
            return progress_card(
                title,
                tr(
                    lang,
                    "Copying selected instance files and settings...",
                    "جارٍ نسخ ملفات وإعدادات النسخة المحددة...",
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

        let trimmed = self.new_name.trim();
        let has_invalid_chars = trimmed.chars().any(|c| {
            matches!(
                c,
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'
            )
        });
        let already_exists = existing_instances
            .is_some_and(|list| list.iter().any(|n| n.eq_ignore_ascii_case(trimmed)));

        let validation_err: Option<&'static str> = if trimmed.is_empty() {
            Some(tr(
                lang,
                "Please enter a name for the new instance.",
                "يرجى إدخال اسم للنسخة الجديدة.",
            ))
        } else if has_invalid_chars {
            Some(tr(
                lang,
                "Instance name cannot contain / \\ : * ? \" < > |",
                "لا يمكن أن يحتوي الاسم على الرموز / \\ : * ? \" < > |",
            ))
        } else if already_exists {
            Some(tr(
                lang,
                "An instance with this name already exists.",
                "توجد نسخة بهذا الاسم بالفعل.",
            ))
        } else {
            None
        };

        let mut folder_choices = vec![FolderChoice {
            id: None,
            label: tr(
                lang,
                "Same location / Root",
                "نفس المكان / القائمة الرئيسية",
            )
            .to_owned(),
        }];
        if let Some(sb) = sidebar {
            for (id, path) in sb.all_folders() {
                folder_choices.push(FolderChoice {
                    id: Some(id),
                    label: path,
                });
            }
        }
        let selected_folder = folder_choices
            .iter()
            .find(|c| c.id == self.target_folder)
            .cloned()
            .or_else(|| folder_choices.first().cloned());

        let header = row![
            back_button_lang(lang).on_press(back_to_launch_screen(None)),
            column![
                widget::text(if lang == "ar" {
                    format!("نسخ النسخة «{}» مع التخصيص", self.source.get_name())
                } else {
                    format!("Duplicate \"{}\"", self.source.get_name())
                })
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Choose a new name, destination folder, and exactly what to copy.",
                    "اختر اسمًا جديدًا ومجلد الوجهة والملفات التي تريد نسخها بالضبط.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(2),
        ]
        .spacing(14)
        .align_y(Alignment::Center);

        let name_card = widget::container(
            column![
                widget::text(tr(lang, "New Instance Name", "اسم النسخة الجديدة"))
                    .size(13)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text_input(
                    tr(lang, "Enter instance name...", "أدخل اسم النسخة..."),
                    &self.new_name,
                )
                .size(14)
                .padding([9, 12])
                .on_input(|s| DuplicateInstanceMessage::NameInput(s).into())
                .on_submit_maybe(
                    validation_err
                        .is_none()
                        .then_some(DuplicateInstanceMessage::Start.into()),
                ),
            ]
            .push_maybe(validation_err.map(|msg| {
                widget::text(msg)
                    .size(12)
                    .style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_amber()),
                    })
                    .shaping(widget::text::Shaping::Advanced)
            }))
            .push(widget::Space::with_height(4))
            .push(
                widget::text(tr(lang, "Destination Folder", "المجلد الوجهة"))
                    .size(13)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
            )
            .push(
                widget::pick_list(folder_choices, selected_folder, |c| {
                    DuplicateInstanceMessage::TargetFolder(c.id).into()
                })
                .padding([8, 12])
                .width(Length::Fill)
                .text_shaping(widget::text::Shaping::Advanced),
            )
            .spacing(8),
        )
        .padding(16)
        .width(Length::Fill)
        .style(LauncherTheme::style_card);

        let opt = |label: &'static str,
                   hint: &'static str,
                   checked: bool,
                   msg: fn(bool) -> DuplicateInstanceMessage| {
            column![
                widget::checkbox(label, checked)
                    .text_shaping(widget::text::Shaping::Advanced)
                    .size(15)
                    .text_size(14)
                    .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::White)))
                    .on_toggle(move |b| msg(b).into()),
                widget::text(hint)
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(2)
        };

        let options_card = widget::container(
            column![
                widget::text(tr(lang, "What to copy", "ما الذي تريد نسخه؟"))
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                opt(
                    tr(lang, "Mods & Mod Index", "المودات وفهرس المودات"),
                    tr(
                        lang,
                        "Copies installed .jar mods and mod manager metadata (loader is always kept).",
                        "ينسخ ملفات المودات وبيانات مدير المودات (محمّل المودات يُحفظ دائمًا).",
                    ),
                    self.copy_mods,
                    DuplicateInstanceMessage::ToggleMods,
                ),
                opt(
                    tr(lang, "Settings & Configs", "الإعدادات وملفات التخصيص"),
                    tr(
                        lang,
                        "Copies config/, options.txt, keybinds, and server list.",
                        "ينسخ مجلد config وملف options.txt وإعدادات المفاتيح وقائمة السيرفرات.",
                    ),
                    self.copy_configs,
                    DuplicateInstanceMessage::ToggleConfigs,
                ),
                opt(
                    tr(lang, "Worlds (Saves)", "العوالم المحفوظة (Saves)"),
                    tr(
                        lang,
                        "Copies singleplayer worlds. Uncheck for a fresh start with the same setup.",
                        "ينسخ عوالم اللعب الفردي. ألغِ التحديد لبداية جديدة بنفس الإعدادات.",
                    ),
                    self.copy_worlds,
                    DuplicateInstanceMessage::ToggleWorlds,
                ),
                opt(
                    tr(lang, "Resource Packs, Shaders & Data Packs", "حزم الموارد والشيدرز والداتاباك"),
                    tr(
                        lang,
                        "Copies resourcepacks/, shaderpacks/, and datapacks/.",
                        "ينسخ مجلدات resourcepacks و shaderpacks و datapacks.",
                    ),
                    self.copy_packs,
                    DuplicateInstanceMessage::TogglePacks,
                ),
                opt(
                    tr(lang, "Screenshots", "لقطات الشاشة"),
                    tr(
                        lang,
                        "Copies saved in-game screenshots.",
                        "ينسخ لقطات الشاشة المحفوظة داخل اللعبة.",
                    ),
                    self.copy_screenshots,
                    DuplicateInstanceMessage::ToggleScreenshots,
                ),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::Fill)
        .style(LauncherTheme::style_card_accent);

        let footer = row![
            widget::horizontal_space(),
            widget::button(
                widget::text(tr(lang, "Cancel", "إلغاء"))
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([9, 18])
            .style(LauncherTheme::style_button_glass)
            .on_press(back_to_launch_screen(None)),
            button_with_icon(
                icons::floppydisk_s(14),
                tr(lang, "Duplicate Instance", "إنشاء النسخة المنسوخة"),
                14,
            )
            .padding([9, 22])
            .style(LauncherTheme::style_button_primary)
            .on_press_maybe(
                validation_err
                    .is_none()
                    .then_some(DuplicateInstanceMessage::Start.into()),
            ),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        widget::scrollable(
            widget::container(
                column![header, name_card, options_card, footer]
                    .spacing(14)
                    .max_width(680),
            )
            .padding(20)
            .width(Length::Fill)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .into()
    }
}
