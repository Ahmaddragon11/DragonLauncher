use iced::{
    Length,
    widget::{self, column, row},
};
use ql_mod_manager::store::{LocalMod, ModId, QueryType, SelectedMod};

use crate::{
    icons,
    menu_renderer::{Column, Element, back_button_lang, tr, tsubtitle, underline},
    state::{ExportModsTextMessage, ManageModsMessage, MenuExportModsText, Message},
    stylesheet::{
        color::Color,
        styles::{BORDER_RADIUS, LauncherTheme},
        widgets::StyleButton,
    },
};

impl MenuExportModsText {
    pub fn view(&'_ self) -> Element<'_> {
        let lang = &self.ui_lang;
        if self.selected_mods.is_empty() {
            return self.get_top_section().padding(25).into();
        }

        widget::scrollable(
            column![
                self.get_top_section(),
                self.get_controls(),
                column![
                    widget::text(tr(lang, "Preview:", "المعاينة:"))
                        .size(18)
                        .style(|theme: &LauncherTheme| { theme.style_text(Color::Light) })
                        .shaping(widget::text::Shaping::Advanced),
                    widget::container(self.get_preview_content())
                        .style(|theme: &LauncherTheme| {
                            theme.style_container_round_box(0.0, Color::ExtraDark, BORDER_RADIUS)
                        })
                        .padding(15)
                        .width(Length::Fill),
                ]
                .spacing(10)
            ]
            .spacing(25)
            .padding(25),
        )
        .style(LauncherTheme::style_scrollable_flat_dark)
        .into()
    }

    fn get_controls<'a>(&'a self) -> Column<'a> {
        let lang = &self.ui_lang;
        column![
            widget::text(tr(lang, "Choose export format:", "اختر تنسيق التصدير:"))
                .size(20)
                .shaping(widget::text::Shaping::Advanced),
            row![
                icons::file_info_s(28),
                column![
                    widget::text(tr(lang, "Export as Plain Text", "تصدير كنص عادٍ"))
                        .size(17)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Simple text file with mod names, one per line",
                        "ملف نصي بسيط بأسماء المودات، اسم في كل سطر"
                    ))
                        .size(13)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(4),
                widget::horizontal_space(),
                row![
                    widget::button(
                        widget::text(tr(lang, "Copy", "نسخ"))
                            .size(14)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                        .padding([8, 16])
                        .on_press(ExportModsTextMessage::CopyPlainTextToClipboard.into()),
                    widget::button(
                        widget::text(tr(lang, "Save", "حفظ"))
                            .size(14)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                        .padding([8, 16])
                        .style(|theme: &LauncherTheme, status| {
                            theme.style_button(status, StyleButton::FlatDark)
                        })
                        .on_press(ExportModsTextMessage::ExportAsPlainText.into()),
                ]
                .spacing(12)
            ]
            .spacing(20)
            .align_y(iced::Alignment::Center)
            .padding([10, 20]),
            row![
                icons::file_info_s(28),
                column![
                    widget::text(tr(lang, "Export as Markdown", "تصدير كـ Markdown"))
                        .size(17)
                        .style(|theme: &LauncherTheme| { theme.style_text(Color::Light) })
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Markdown file with clickable mod links",
                        "ملف Markdown بروابط مودات قابلة للنقر"
                    ))
                        .size(13)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(4),
                widget::horizontal_space(),
                row![
                    widget::button(
                        widget::text(tr(lang, "Copy", "نسخ"))
                            .size(14)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                        .padding([8, 16])
                        .on_press(ExportModsTextMessage::CopyMarkdownToClipboard.into()),
                    widget::button(
                        widget::text(tr(lang, "Save", "حفظ"))
                            .size(14)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                        .padding([8, 16])
                        .style(|theme: &LauncherTheme, status| {
                            use crate::stylesheet::widgets::StyleButton;
                            theme.style_button(status, StyleButton::FlatDark)
                        })
                        .on_press(ExportModsTextMessage::ExportAsMarkdown.into())
                ]
                .spacing(12)
            ]
            .spacing(20)
            .align_y(iced::Alignment::Center)
            .padding([10, 20])
        ]
        .spacing(5)
    }

    fn get_top_section(&self) -> Column<'_> {
        let len = self.selected_mods.len();
        let lang = &self.ui_lang;

        column![
            row![
                back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
                widget::text(tr(lang, "Export Mods List", "تصدير قائمة المودات"))
                    .size(24)
                    .style(|theme: &LauncherTheme| { theme.style_text(Color::Light) })
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(15)
            .align_y(iced::Alignment::Center),
            widget::text(if len == 0 {
                tr(
                    lang,
                    "No mods selected - please select some mods first",
                    "لم يتم تحديد مودات - يُرجى تحديد بعض المودات أولًا"
                )
                .to_string()
            } else if lang == "ar" {
                match len {
                    1 => "تم تحديد مود واحد للتصدير".to_string(),
                    2 => "تم تحديد مودين للتصدير".to_string(),
                    _ => format!("{len} مود محدد للتصدير"),
                }
            } else {
                format!(
                    "{} mod{} selected for export",
                    len,
                    if len == 1 { "" } else { "s" }
                )
            })
            .style(move |theme: &LauncherTheme| {
                if len > 0 {
                    theme.style_text(Color::SecondLight)
                } else {
                    theme.style_text(Color::SecondDark)
                }
            })
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(20)
    }

    fn get_preview_content(&'_ self) -> Element<'_> {
        const ELEM_HEIGHT: u16 = 26;
        let lang = &self.ui_lang;

        let mut preview_elements = Vec::new();

        for selected_mod in &self.selected_mods {
            match selected_mod {
                SelectedMod::Downloaded { name, id } => {
                    let url = match id {
                        ModId::Modrinth(mod_id) => {
                            format!("https://modrinth.com/mod/{mod_id}")
                        }
                        ModId::Curseforge(mod_id) => {
                            format!("https://www.curseforge.com/projects/{mod_id}")
                        }
                    };

                    let link_element = widget::button(
                        row![
                            widget::Space::with_width(5),
                            widget::text("-")
                                .size(13)
                                .style(|theme: &LauncherTheme| theme.style_text(Color::Mid)),
                            underline(widget::text(&**name).size(13), Color::Light),
                            widget::text("→").size(13).style(tsubtitle)
                        ]
                        .height(Length::Fill)
                        .align_y(iced::Alignment::Center)
                        .spacing(8),
                    )
                    .style(|theme: &LauncherTheme, status| {
                        use crate::stylesheet::widgets::StyleButton;
                        theme.style_button(status, StyleButton::FlatExtraDark)
                    })
                    .padding(0)
                    .height(ELEM_HEIGHT)
                    .on_press(Message::CoreOpenLink(url));

                    preview_elements.push(link_element.into());
                }
                SelectedMod::Local(LocalMod(file_name, project_type)) => {
                    if *project_type != QueryType::Mods {
                        continue;
                    }

                    let display_name = file_name
                        .strip_suffix(".jar")
                        .or_else(|| file_name.strip_suffix(".zip"))
                        .unwrap_or(file_name);

                    let text_element = row![
                        widget::Space::with_width(5),
                        widget::text("-")
                            .size(13)
                            .style(|theme: &LauncherTheme| theme.style_text(Color::Mid)),
                        widget::text(display_name)
                            .size(13)
                            .style(|theme: &LauncherTheme| theme.style_text(Color::Light)),
                        widget::text(tr(lang, "(local)", "(محلي)"))
                            .size(12)
                            .style(|theme: &LauncherTheme| theme.style_text(Color::Mid))
                            .shaping(widget::text::Shaping::Advanced)
                    ]
                    .align_y(iced::Alignment::Center)
                    .height(ELEM_HEIGHT)
                    .spacing(8);

                    preview_elements.push(text_element.into());
                }
            }
        }

        widget::column(preview_elements).spacing(5).into()
    }
}
