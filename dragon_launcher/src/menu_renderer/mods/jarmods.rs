use iced::{
    Length,
    widget::{self, column, row},
};
use ql_core::Instance;

use crate::{
    icons,
    menu_renderer::{Element, back_button_lang, button_with_icon, link, tr},
    state::{ManageJarModsMessage, ManageModsMessage, MenuEditJarMods, Message, SelectedState},
    stylesheet::{color::Color, styles::LauncherTheme},
};

impl MenuEditJarMods {
    pub fn view<'a>(&'a self, selected_instance: &'a Instance) -> Element<'a> {
        let lang = &self.ui_lang;
        let menu_main = row![
            widget::container(
                widget::scrollable(
                    column![
                        back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
                        column![
                            button_with_icon(
                                icons::folder_s(14),
                                tr(lang, "Open Folder", "فتح المجلد"),
                                14
                            ).on_press_with(
                                || {
                                    let path =
                                        selected_instance.get_instance_path().join("jarmods");
                                    Message::CoreOpenPath(path)
                                }
                            ),
                            button_with_icon(
                                icons::new_s(14),
                                tr(lang, "Add file", "إضافة ملف"),
                                14
                            )
                                .on_press(ManageJarModsMessage::AddFile.into()),
                        ]
                        .spacing(5),
                        row![
                            widget::text(tr(
                                lang,
                                "You can find some good jar mods at ",
                                "يمكنك العثور على بعض مودات Jar المفيدة في "
                            ))
                            .shaping(widget::text::Shaping::Advanced),
                            link("McArchive", "https://mcarchive.net".to_owned()),
                        ]
                        .wrap(),
                        widget::horizontal_rule(1),
                        column![
                            widget::text(tr(
                                lang,
                                "WARNING: JarMods are mainly for OLD Minecraft versions.",
                                "تحذير: مودات Jar مخصصة أساسًا لإصدارات Minecraft القديمة."
                            ))
                            .shaping(widget::text::Shaping::Advanced),
                            widget::Space::with_height(5),
                            widget::text(tr(
                                lang,
                                "This is easier than copying .class files into Minecraft's jar",
                                "هذا أسهل من نسخ ملفات ‎.class‎ إلى ملف Jar الخاص بـ Minecraft"
                            ))
                            .size(12)
                            .shaping(widget::text::Shaping::Advanced),
                            widget::text(tr(
                                lang,
                                "If you just want some mods (for newer Minecraft), click Back",
                                "إذا أردت فقط بعض المودات (لإصدارات Minecraft الأحدث)، انقر رجوع"
                            ))
                            .size(12)
                            .shaping(widget::text::Shaping::Advanced),
                        ],
                    ]
                    .padding(10)
                    .spacing(10)
                )
                .style(LauncherTheme::style_scrollable_flat_dark)
                .height(Length::Fill)
            )
            .width(250)
            .style(|n| n.style_container_sharp_box(0.0, Color::Dark)),
            self.get_mod_list()
        ];

        if self.drag_and_drop_hovered {
            widget::stack!(
                menu_main,
                widget::center(widget::button(
                    widget::text(tr(
                        lang,
                        "Drag and drop JarMod files to add them",
                        "اسحب ملفات JarMod وأفلتها هنا لإضافتها"
                    ))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced)
                ))
            )
            .into()
        } else {
            menu_main.into()
        }
    }

    fn get_mod_list(&'_ self) -> Element<'_> {
        let lang = &self.ui_lang;
        if self.jarmods.mods.is_empty() {
            return column![
                widget::text(tr(lang, "Add some mods to get started", "أضف بعض المودات للبدء"))
                    .shaping(widget::text::Shaping::Advanced)
            ]
                .spacing(10)
                .padding(10)
                .width(Length::Fill)
                .into();
        }

        widget::container(
            column![
                column![
                    widget::text(tr(
                        lang,
                        "Select some JarMods to perform actions on them",
                        "حدّد بعض مودات JarMod لتنفيذ إجراءات عليها"
                    ))
                    .size(14)
                    .shaping(widget::text::Shaping::Advanced),
                    row![
                        widget::button(
                            widget::text(tr(lang, "Delete", "حذف"))
                                .shaping(widget::text::Shaping::Advanced)
                        )
                            .on_press(ManageJarModsMessage::DeleteSelected.into()),
                        widget::button(
                            widget::text(tr(lang, "Toggle", "تبديل"))
                                .shaping(widget::text::Shaping::Advanced)
                        )
                            .on_press(ManageJarModsMessage::ToggleSelected.into()),
                        widget::button(widget::text(
                            if matches!(self.selected_state, SelectedState::All) {
                                tr(lang, "Unselect All", "إلغاء تحديد الكل")
                            } else {
                                tr(lang, "Select All", "تحديد الكل")
                            }
                        )
                        .shaping(widget::text::Shaping::Advanced))
                        .on_press(ManageJarModsMessage::SelectAll.into()),
                        widget::button(icons::arrow_up())
                            .on_press(ManageJarModsMessage::MoveUp.into()),
                        widget::button(icons::arrow_down())
                            .on_press(ManageJarModsMessage::MoveDown.into()),
                    ]
                    .spacing(5)
                    .wrap()
                ]
                .padding(10)
                .spacing(5),
                self.get_mod_list_contents(),
            ]
            .spacing(10),
        )
        .style(|n| n.style_container_sharp_box(0.0, Color::ExtraDark))
        .into()
    }

    fn get_mod_list_contents(&self) -> Element<'_> {
        let disabled: &'static str = if self.ui_lang == "ar" {
            "(معطّل) "
        } else {
            "(DISABLED) "
        };
        widget::scrollable(
            widget::column({
                self.jarmods.mods.iter().map(|jarmod| {
                    widget::checkbox(
                        format!(
                            "{}{}",
                            if jarmod.enabled { "" } else { disabled },
                            jarmod.filename
                        ),
                        self.selected_mods.contains(&jarmod.filename),
                    )
                    .on_toggle(move |t| {
                        ManageJarModsMessage::ToggleCheckbox(jarmod.filename.clone(), t).into()
                    })
                    .into()
                })
            })
            .padding(10)
            .spacing(10),
        )
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
