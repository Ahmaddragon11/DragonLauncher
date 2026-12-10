use iced::{
    Length,
    widget::{self, column, row},
};

use crate::{
    icons,
    menu_renderer::{Element, back_button_lang, back_to_launch_screen, button_with_icon, tr},
    state::{MenuExportInstance, Message},
};

impl MenuExportInstance {
    pub fn view(&'_ self, tick_timer: usize) -> Element<'_> {
        let lang = &self.ui_lang;
        column![
            back_button_lang(lang).on_press(back_to_launch_screen(None)),
            widget::text(tr(
                lang,
                "Select the contents of the \".minecraft\" folder you want to keep",
                "اختر محتويات مجلد ‎.minecraft‎ التي تريد الاحتفاظ بها"
            ))
            .shaping(widget::text::Shaping::Advanced),
            widget::scrollable(if let Some(entries) = &self.entries {
                widget::column(entries.iter().enumerate().map(|(i, (entry, enabled))| {
                    let name = if entry.is_file {
                        entry.name.clone()
                    } else {
                        format!("{}/", entry.name)
                    };
                    widget::checkbox(name, *enabled)
                        .on_toggle(move |t| Message::ExportInstanceToggleItem(i, t))
                        .into()
                }))
                .padding(5)
            } else {
                let dots = ".".repeat((tick_timer % 3) + 1);
                let text = if lang == "ar" {
                    format!("جارٍ التحميل{dots}")
                } else {
                    format!("Loading{dots}")
                };
                column![
                    widget::text(text).shaping(widget::text::Shaping::Advanced)
                ]
            })
            .width(Length::Fill)
            .height(Length::Fill),
            column![
                widget::text(tr(lang, "Format:", "التنسيق:"))
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
                row![
                    widget::pick_list(["DragonLauncher"], Some("DragonLauncher"), |_| {
                        Message::Nothing
                    })
                    .text_line_height(1.68),
                    button_with_icon(icons::floppydisk(), tr(lang, "Export", "تصدير"), 16)
                        .on_press(Message::ExportInstanceStart),
                ]
                .spacing(5)
                .wrap()
            ]
            .spacing(2),
        ]
        .padding(10)
        .spacing(10)
        .into()
    }
}
