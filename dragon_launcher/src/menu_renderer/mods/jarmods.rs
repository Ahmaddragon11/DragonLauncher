use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::Instance;

use crate::{
    icons,
    menu_renderer::{Element, back_button_lang, barthin, button_with_icon, link, tr, tsubtitle},
    state::{ManageJarModsMessage, ManageModsMessage, MenuEditJarMods, Message, SelectedState},
    stylesheet::{color::Color, styles::LauncherTheme},
};

impl MenuEditJarMods {
    pub fn view<'a>(&'a self, selected_instance: &'a Instance) -> Element<'a> {
        let lang = &self.ui_lang;
        let sidebar = widget::container(
            widget::scrollable(
                column![
                    back_button_lang(lang)
                        .padding([8, 14])
                        .width(Length::Fill)
                        .on_press(ManageModsMessage::Open.into()),
                    widget::container(
                        column![
                            button_with_icon(
                                icons::new_s(14),
                                tr(lang, "Add JarMod File", "إضافة ملف JarMod"),
                                13
                            )
                            .padding([9, 14])
                            .width(Length::Fill)
                            .style(LauncherTheme::style_button_primary)
                            .on_press(ManageJarModsMessage::AddFile.into()),
                            button_with_icon(
                                icons::folder_s(14),
                                tr(lang, "Open Folder", "فتح المجلد"),
                                13
                            )
                            .padding([8, 14])
                            .width(Length::Fill)
                            .style(LauncherTheme::style_button_glass)
                            .on_press_with(|| {
                                let path = selected_instance.get_instance_path().join("jarmods");
                                Message::CoreOpenPath(path)
                            }),
                        ]
                        .spacing(8)
                    )
                    .padding(12)
                    .width(Length::Fill)
                    .style(LauncherTheme::style_card),
                    widget::container(
                        column![
                            row![
                                widget::text(tr(
                                    lang,
                                    "Find classic jar mods at ",
                                    "يمكنك العثور على مودات Jar في "
                                ))
                                .size(12)
                                .style(tsubtitle)
                                .shaping(widget::text::Shaping::Advanced),
                                link("McArchive", "https://mcarchive.net".to_owned()),
                            ]
                            .wrap(),
                            widget::horizontal_rule(1).style(barthin),
                            widget::text(tr(
                                lang,
                                "JarMods are mainly for OLD Minecraft versions.",
                                "مودات Jar مخصصة أساسًا لإصدارات Minecraft القديمة."
                            ))
                            .size(12)
                            .style(|t: &LauncherTheme| widget::text::Style {
                                color: Some(t.accent_amber()),
                            })
                            .shaping(widget::text::Shaping::Advanced),
                            widget::text(tr(
                                lang,
                                "Easier than copying .class files into Minecraft's jar. For modern versions, click Back and use the Mod Store.",
                                "أسهل من نسخ ملفات .class داخل ملف اللعبة. للإصدارات الحديثة، اضغط رجوع واستخدم متجر المودات."
                            ))
                            .size(11)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(8)
                    )
                    .padding(12)
                    .width(Length::Fill)
                    .style(LauncherTheme::style_card),
                ]
                .padding(12)
                .spacing(12),
            )
            .style(LauncherTheme::style_scrollable_flat_dark)
            .height(Length::Fill),
        )
        .width(260)
        .style(|n: &LauncherTheme| n.style_container_sharp_box(0.0, Color::ExtraDark));

        let menu_main = if lang == "ar" {
            row![
                self.get_mod_list(),
                widget::vertical_rule(1).style(barthin),
                sidebar,
            ]
        } else {
            row![
                sidebar,
                widget::vertical_rule(1).style(barthin),
                self.get_mod_list(),
            ]
        };

        if self.drag_and_drop_hovered {
            widget::stack!(
                menu_main,
                widget::center(
                    widget::container(
                        widget::text(tr(
                            lang,
                            "Drag and drop JarMod files to add them",
                            "اسحب ملفات JarMod وأفلتها هنا لإضافتها"
                        ))
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding(24)
                    .style(LauncherTheme::style_card_accent)
                )
            )
            .into()
        } else {
            menu_main.into()
        }
    }

    fn get_mod_list(&'_ self) -> Element<'_> {
        let lang = &self.ui_lang;
        if self.jarmods.mods.is_empty() {
            return widget::center(
                widget::container(
                    column![
                        widget::text(tr(lang, "No JarMods installed", "لا توجد ملفات JarMod مثبّتة"))
                            .size(18)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text(tr(
                            lang,
                            "Add a .zip or .jar patch file from the sidebar or drag and drop it here.",
                            "أضف ملف تصحيح .zip أو .jar من الشريط الجانبي أو اسحبه وأفلته هنا."
                        ))
                        .size(13)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(8)
                    .align_x(Alignment::Center),
                )
                .padding(28)
                .style(LauncherTheme::style_card),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        }

        let toolbar = widget::container(
            column![
                widget::text(tr(
                    lang,
                    "JarMod Patches (order matters — top loads first)",
                    "تصحيحات JarMod (الترتيب مهم — الأعلى يُحمَّل أولًا)"
                ))
                .size(15)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
                row![
                    button_with_icon(icons::bin_s(13), tr(lang, "Delete", "حذف"), 13)
                        .padding([7, 12])
                        .style(LauncherTheme::style_button_danger)
                        .on_press(ManageJarModsMessage::DeleteSelected.into()),
                    widget::button(
                        widget::text(tr(lang, "Toggle", "تبديل"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([7, 14])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(ManageJarModsMessage::ToggleSelected.into()),
                    widget::button(
                        widget::text(if matches!(self.selected_state, SelectedState::All) {
                            tr(lang, "Unselect All", "إلغاء تحديد الكل")
                        } else {
                            tr(lang, "Select All", "تحديد الكل")
                        })
                        .size(13)
                        .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([7, 14])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(ManageJarModsMessage::SelectAll.into()),
                    widget::button(icons::arrow_up_s(13))
                        .padding([7, 10])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(ManageJarModsMessage::MoveUp.into()),
                    widget::button(icons::arrow_down_s(13))
                        .padding([7, 10])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(ManageJarModsMessage::MoveDown.into()),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .wrap()
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(LauncherTheme::style_card);

        widget::container(column![toolbar, self.get_mod_list_contents()].spacing(12))
            .padding(14)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|n: &LauncherTheme| n.style_container_bg(0.0, None))
            .into()
    }

    fn get_mod_list_contents(&self) -> Element<'_> {
        let disabled: &'static str = if self.ui_lang == "ar" {
            "(معطّل) "
        } else {
            "(DISABLED) "
        };
        widget::scrollable(
            widget::column(self.jarmods.mods.iter().map(|jarmod| {
                let is_sel = self.selected_mods.contains(&jarmod.filename);
                widget::container(
                    widget::checkbox(
                        format!(
                            "{}{}",
                            if jarmod.enabled { "" } else { disabled },
                            jarmod.filename
                        ),
                        is_sel,
                    )
                    .text_shaping(widget::text::Shaping::Advanced)
                    .size(15)
                    .text_size(14)
                    .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::White)))
                    .on_toggle(move |t| {
                        ManageJarModsMessage::ToggleCheckbox(jarmod.filename.clone(), t).into()
                    }),
                )
                .padding([10, 14])
                .width(Length::Fill)
                .style(LauncherTheme::style_card)
                .into()
            }))
            .spacing(8),
        )
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
