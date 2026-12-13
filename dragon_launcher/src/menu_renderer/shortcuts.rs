use crate::{
    icons,
    menu_renderer::{
        Column, Element, back_button_lang, back_to_launch_screen, button_with_icon, tooltip, tr,
        tsubtitle,
    },
    state::{AccountState, MenuShortcut, Message, ShortcutMessage},
    stylesheet::styles::LauncherTheme,
};
use cfg_if::cfg_if;
use iced::{
    Alignment, Length,
    widget::{self, column, row},
};

cfg_if!(if #[cfg(target_os = "windows")] {
    const MENU_NAME: &str = "the Start Menu";
    const MENU_NAME_AR: &str = "قائمة البدء";
    const SHOW_DESC: bool = true;
    const FOLDER_BUTTON_WIDTH: u16 = 120;
} else if #[cfg(target_os = "macos")] {
    const MENU_NAME: &str = "Applications";
    const MENU_NAME_AR: &str = "التطبيقات";
    const SHOW_DESC: bool = false; // Shortcut description is unsupported on macOS
    const FOLDER_BUTTON_WIDTH: u16 = 140;
} else {
    const MENU_NAME: &str = "the Applications Menu";
    const MENU_NAME_AR: &str = "قائمة التطبيقات";
    const SHOW_DESC: bool = true;
    const FOLDER_BUTTON_WIDTH: u16 = 150;
});

impl MenuShortcut {
    pub fn view<'a>(&'a self, accounts: &'a [String]) -> Element<'a> {
        let action_buttons = self.get_action_buttons();
        let lang = &self.ui_lang;

        widget::scrollable(
            column![
                row![
                    back_button_lang(lang).on_press(back_to_launch_screen(None)),
                    widget::text(tr(lang, "Create Launch Shortcut", "إنشاء اختصار تشغيل"))
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::horizontal_space(),
                    open_folder_button(lang),
                ]
                .align_y(Alignment::Center)
                .spacing(16),
                column![
                    widget::text(if lang == "ar" {
                        format!("شغّل النسخة مباشرة من {MENU_NAME_AR}/سطح المكتب، بنقرة واحدة")
                    } else {
                        format!("Launch the instance directly from {MENU_NAME}/Desktop, with a single click")
                    })
                    .size(14)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Note: You can manually pin this to Taskbar/Dock/Panel later",
                        "ملاحظة: يمكنك لاحقًا تثبيته يدويًا على شريط المهام/قاعدة التطبيقات/اللوحة"
                    ))
                        .size(12)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .spacing(5),
                // Shortcut information (name, account, etc.)
                self.get_info_fields(accounts),
                action_buttons,
            ]
            .width(Length::Fill)
            .padding(16)
            .spacing(12),
        )
        .style(|t: &LauncherTheme, s| t.style_scrollable_flat_dark(s))
        .into()
    }

    fn get_action_buttons(&self) -> widget::Row<'_, Message, LauncherTheme> {
        fn tooltip_maybe<'a>(t: Option<&'a str>, e: impl Into<Element<'a>>) -> Element<'a> {
            if let Some(t) = t {
                tooltip(e, t, widget::tooltip::Position::FollowCursor).into()
            } else {
                e.into()
            }
        }

        let disabled_tooltip = self.get_disabled_tooltip();
        let lang = &self.ui_lang;
        let action_button_menu = if lang == "ar" {
            format!("إضافة إلى {MENU_NAME_AR}")
        } else {
            format!("Add to {MENU_NAME}")
        };

        row![
            widget::container(
                column![
                    widget::checkbox(action_button_menu, self.add_to_menu)
                        .text_shaping(widget::text::Shaping::Advanced)
                        .on_toggle(|t| ShortcutMessage::ToggleAddToMenu(t).into())
                        .size(12)
                        .text_size(12),
                    widget::checkbox(
                        tr(lang, "Add to Desktop", "إضافة إلى سطح المكتب"),
                        self.add_to_desktop
                    )
                    .text_shaping(widget::text::Shaping::Advanced)
                    .on_toggle(|t| ShortcutMessage::ToggleAddToDesktop(t).into())
                    .size(12)
                    .text_size(12),
                    widget::Space::with_height(4),
                    tooltip_maybe(
                        disabled_tooltip,
                        button_with_icon(
                            icons::checkmark_s(14),
                            tr(lang, "Create Shortcut", "إنشاء الاختصار"),
                            14
                        )
                        .on_press_maybe(
                            disabled_tooltip
                                .is_none()
                                .then_some(ShortcutMessage::SaveMenu.into())
                        )
                    ),
                ]
                .spacing(1)
            )
            .padding([10, 10]),
            widget::container(column![
                widget::text(tr(
                    lang,
                    "Or save a shortcut file to use anywhere",
                    "أو احفظ ملف اختصار لاستخدامه في أي مكان"
                ))
                .size(14)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "(May not work everywhere)",
                    "(قد لا يعمل في كل مكان)"
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(5),
                tooltip_maybe(
                    disabled_tooltip,
                    button_with_icon(
                        icons::floppydisk_s(14),
                        tr(lang, "Export Shortcut File...", "تصدير ملف الاختصار..."),
                        14
                    )
                    .on_press_maybe(
                        disabled_tooltip
                            .is_none()
                            .then_some(ShortcutMessage::SaveCustom.into())
                    )
                ),
            ])
            .padding(10)
        ]
        .spacing(10)
    }

    fn get_disabled_tooltip(&self) -> Option<&'static str> {
        let lang = &self.ui_lang;
        if self.shortcut.name.is_empty() {
            Some(tr(lang, "Shortcut name is empty", "اسم الاختصار فارغ"))
        } else if self.account == AccountState::OFFLINE_ACCOUNT_NAME {
            if self.account_offline.trim().is_empty() {
                Some(tr(lang, "Username is empty", "اسم المستخدم فارغ"))
            } else if self.account_offline.contains(' ') {
                Some(tr(
                    lang,
                    "Username has spaces",
                    "اسم المستخدم يحتوي على مسافات",
                ))
            } else {
                None
            }
        } else {
            None
        }
    }

    fn get_info_fields<'a>(&'a self, accounts: &'a [String]) -> Column<'a> {
        fn ifield<'a>(
            name: &'a str,
            elem: impl Into<Element<'a>>,
        ) -> widget::Row<'a, Message, LauncherTheme> {
            row![
                widget::text(name)
                    .size(14)
                    .width(100)
                    .shaping(widget::text::Shaping::Advanced),
                elem.into()
            ]
            .spacing(10)
            .align_y(Alignment::Center)
        }

        let lang = &self.ui_lang;

        column![ifield(
            tr(lang, "Name:", "الاسم:"),
            widget::text_input(tr(lang, "(Required)", "(مطلوب)"), &self.shortcut.name)
                .size(14)
                .on_input(|n| ShortcutMessage::EditName(n).into())
        )]
        .push_maybe(SHOW_DESC.then(|| {
            ifield(
                tr(lang, "Description:", "الوصف:"),
                widget::text_input(
                    tr(lang, "Leave blank for none", "اتركه فارغًا لعدم وجود وصف"),
                    &self.shortcut.description,
                )
                .size(14)
                .on_input(|n| ShortcutMessage::EditDescription(n).into()),
            )
        }))
        .push(ifield(
            tr(lang, "Account:", "الحساب:"),
            row![
                widget::pick_list(accounts, Some(&self.account), |n| {
                    ShortcutMessage::AccountSelected(n).into()
                })
                .text_size(14)
                .width(Length::Fill)
            ]
            .push_maybe(
                (self.account == AccountState::OFFLINE_ACCOUNT_NAME).then_some(
                    widget::text_input(
                        tr(lang, "Enter username...", "أدخل اسم المستخدم..."),
                        &self.account_offline,
                    )
                    .size(14)
                    .width(Length::Fill)
                    .on_input(|n| ShortcutMessage::AccountOffline(n).into()),
                ),
            )
            .spacing(5),
        ))
        .spacing(5)
        .padding([0, 1])
    }
}

fn open_folder_button(lang: &str) -> widget::Button<'static, Message, LauncherTheme> {
    let label = if lang == "ar" {
        format!("فتح مجلد {MENU_NAME_AR}")
    } else {
        format!("Open {MENU_NAME} Folder")
    };
    let width = if lang == "ar" {
        FOLDER_BUTTON_WIDTH + 80
    } else {
        FOLDER_BUTTON_WIDTH
    };
    widget::button(
        row![
            icons::folder_s(14),
            widget::text(label)
                .size(10)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .spacing(10),
    )
    .width(width)
    .on_press(ShortcutMessage::OpenFolder.into())
}
