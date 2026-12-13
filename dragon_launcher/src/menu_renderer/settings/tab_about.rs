use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::{LAUNCHER_VERSION_NAME, WEBSITE};

use crate::{
    icons,
    menu_renderer::{
        Column, button_with_icon, checkered_list, onboarding::IMG_LOGO, settings::IMG_ICED, tr,
        tsubtitle, underline,
    },
    state::Message,
    stylesheet::{color::Color, styles::LauncherTheme, widgets::StyleButton},
};

pub(super) fn view(lang: &str) -> Column<'static> {
    let gpl3_button = widget::button(underline(
        widget::text(tr(lang, "GNU GPLv3 License", "رخصة GPLv3"))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
        Color::Light,
    ))
    .padding(0)
    .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::FlatDark))
    .on_press(Message::LicenseChangeTab(crate::state::LicenseTab::Gpl3));

    let hero = column![
        row![
            widget::container(widget::image(IMG_LOGO.clone()).height(76))
                .padding(8)
                .style(LauncherTheme::style_card_inner),
            column![
                row![
                    widget::text("DragonLauncher")
                        .size(24)
                        .style(|t: &LauncherTheme| t.style_text(Color::White)),
                    widget::container(
                        widget::text(format!("v{LAUNCHER_VERSION_NAME}")).size(11)
                    )
                    .padding([3, 10])
                    .style(LauncherTheme::style_badge),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                widget::text(tr(
                    lang,
                    "By AHMADDRAGON — Fast, native Rust Minecraft Launcher",
                    "تطوير AHMADDRAGON — لانشر ماين كرافت سريع وأصلي بلغة Rust",
                ))
                .size(13)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(4),
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        row![
            button_with_icon(
                icons::globe_s(14),
                tr(lang, "Official Website", "الموقع الرسمي"),
                13,
            )
            .padding([9, 18])
            .style(LauncherTheme::style_button_primary)
            .on_press(Message::CoreOpenLink(WEBSITE.to_owned())),
            button_with_icon(
                icons::refresh_s(14),
                tr(lang, "Check for Updates", "التحقق من التحديثات"),
                13,
            )
            .padding([9, 16])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::UpdateCheckManual),
            widget::button(
                widget::text(tr(lang, "Welcome Screen", "شاشة الترحيب"))
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([9, 14])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::CoreOpenIntro),
            widget::button(
                widget::text(tr(lang, "Licenses", "التراخيص"))
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([9, 14])
            .style(LauncherTheme::style_button_glass)
            .on_press(Message::LicenseOpen),
        ]
        .spacing(8)
        .wrap(),
    ]
    .spacing(14);

    let license_lead = widget::text(tr(
        lang,
        "DragonLauncher is free and open source software under the ",
        "برنامج DragonLauncher حر ومفتوح المصدر بموجب ",
    ))
    .size(12)
    .style(tsubtitle)
    .shaping(widget::text::Shaping::Advanced);

    let license_row = if lang == "ar" {
        row![gpl3_button, license_lead].spacing(4).wrap()
    } else {
        row![license_lead, gpl3_button].wrap()
    };

    let license_card = column![
        widget::text(tr(lang, "Open Source & License", "المصدر المفتوح والترخيص"))
            .size(16)
            .style(|t: &LauncherTheme| t.style_text(Color::White))
            .shaping(widget::text::Shaping::Advanced),
        license_row,
        widget::text(tr(
            lang,
            "No warranty is provided for this software. You're free to share, modify, and redistribute under the same license.",
            "لا يُقدَّم أي ضمان لهذا البرنامج. يمكنك مشاركته وتعديله وإعادة توزيعه بنفس الرخصة.",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
        widget::text(tr(
            lang,
            "DragonLauncher by AHMADDRAGON (2026). If you enjoy this launcher, share it with your friends!",
            "DragonLauncher تطوير AHMADDRAGON (2026). إن أعجبك اللانشر، شاركه مع أصدقائك!",
        ))
        .size(12)
        .shaping(widget::text::Shaping::Advanced),
        widget::button(widget::image(IMG_ICED.clone()).height(34))
            .on_press(Message::CoreOpenLink("https://iced.rs".to_owned()))
            .padding(4)
            .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::Flat)),
    ]
    .spacing(8)
    .width(Length::Fill);

    checkered_list([hero, license_card])
}
