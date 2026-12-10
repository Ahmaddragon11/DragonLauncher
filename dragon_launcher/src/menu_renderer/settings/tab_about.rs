use iced::widget::{self, column, row};

use crate::{
    menu_renderer::{Column, onboarding::IMG_LOGO, settings::IMG_ICED, tr, underline},
    state::Message,
    stylesheet::{color::Color, styles::LauncherTheme, widgets::StyleButton},
};

pub(super) fn view(lang: &str) -> Column<'static> {
    let gpl3_button = widget::button(underline(
        widget::text(tr(lang, "GNU GPLv3 License", "رخصة GPLv3")).size(12),
        Color::Light,
    ))
    .padding(0)
    .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::FlatDark))
    .on_press(Message::LicenseChangeTab(crate::state::LicenseTab::Gpl3));

    let menus = row![
        widget::button(
            widget::text(tr(lang, "Welcome Screen", "شاشة الترحيب")).size(14)
        )
        .on_press(Message::CoreOpenIntro),
        widget::button(widget::text(tr(lang, "Licenses", "التراخيص")).size(14))
            .on_press(Message::LicenseOpen),
    ]
    .spacing(5)
    .wrap();

    column![
        column![
            widget::image(IMG_LOGO.clone()).height(56),
            widget::text(tr(lang, "About DragonLauncher", "حول DragonLauncher"))
                .size(20)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "By AHMADDRAGON — MADE WITH AHMADDRAGON",
                "بواسطة AHMADDRAGON — MADE WITH AHMADDRAGON",
            ))
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(5),
        menus,
        widget::button(widget::image(IMG_ICED.clone()).height(40))
            .on_press(Message::CoreOpenLink("https://iced.rs".to_owned()))
            .padding(5)
            .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::Flat)),
        widget::horizontal_rule(1),
        column![
            row![
                widget::text(tr(
                    lang,
                    "DragonLauncher is free and open source software under the ",
                    "DragonLauncher برنامج حر ومفتوح المصدر بموجب ",
                ))
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
                gpl3_button,
            ]
            .wrap(),
            widget::text(tr(
                lang,
                "No warranty is provided for this software.\nYou're free to share, modify, and redistribute it under the same license.",
                "لا يُقدَّم أي ضمان لهذا البرنامج.\nيمكنك مشاركته وتعديله وإعادة توزيعه بنفس الرخصة.",
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "DragonLauncher by AHMADDRAGON (2026) — MADE WITH AHMADDRAGON.\n\nIf you like this launcher, consider sharing it with your friends.\nEvery new user motivates us to keep working on this :)",
                "DragonLauncher بواسطة AHMADDRAGON (2026) — MADE WITH AHMADDRAGON.\n\nإن أعجبك اللانشر، شاركه مع أصدقائك.\nكل مستخدم جديد يحفّزنا على مواصلة العمل :)",
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .padding(iced::Padding {
            top: 10.0,
            bottom: 10.0,
            left: 15.0,
            right: 10.0,
        })
        .spacing(5),
    ]
    .padding(16)
    .spacing(10)
}
