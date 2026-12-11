use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_auth::AccountType;

use crate::{
    config::LauncherConfig,
    icons,
    menu_renderer::{
        Element, button_with_icon, center_x, get_mode_selector, onboarding::x86_warning_lang,
        settings::get_theme_selector, tr, tsubtitle,
    },
    state::{AccountMessage, MainMenuMessage, MenuWelcome, Message},
    stylesheet::styles::LauncherTheme,
};

use super::IMG_LOGO;

impl MenuWelcome {
    pub fn view<'a>(&'a self, config: &'a LauncherConfig) -> Element<'a> {
        let lang = config.c_language();
        match self {
            MenuWelcome::P1InitialScreen => {
                let card = widget::container(
                    column![
                        row![
                            widget::image(IMG_LOGO.clone()).width(140),
                            column![
                                widget::text(tr(lang, "Welcome to", "مرحبًا بك في"))
                                    .size(18)
                                    .style(tsubtitle)
                                    .shaping(widget::text::Shaping::Advanced),
                                widget::text("DragonLauncher").size(34),
                                widget::text(tr(
                                    lang,
                                    "DragonLauncher — by AHMADDRAGON",
                                    "بواسطة AHMADDRAGON",
                                ))
                                .size(12)
                                .style(tsubtitle)
                                .shaping(widget::text::Shaping::Advanced),
                            ]
                            .spacing(4),
                        ]
                        .spacing(16)
                        .align_y(Alignment::Center),
                        if cfg!(target_arch = "x86") {
                            let e: Element = x86_warning_lang(lang).into();
                            e
                        } else {
                            widget::text(tr(
                                lang,
                                "Play Minecraft your own way!",
                                "العب ماين كرافت بأسلوبك!",
                            ))
                            .size(15)
                            .shaping(widget::text::Shaping::Advanced)
                            .into()
                        },
                        widget::text(tr(
                            lang,
                            "Mods Store · Instances · Old Minecraft Versions",
                            "متجر المودات · النسخ · إصدارات ماين كرافت القديمة",
                        ))
                        .size(13)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                        widget::Space::with_height(8),
                        button_with_icon(icons::play(), tr(lang, "Get Started", "ابدأ الآن"), 16)
                            .padding([11, 28])
                            .style(LauncherTheme::style_button_primary)
                            .on_press(Message::WelcomeContinueToTheme),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(10),
                )
                .padding([30, 40])
                .style(LauncherTheme::style_card_accent);

                column![
                    widget::vertical_space(),
                    center_x(card),
                    widget::vertical_space(),
                ]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            }
            MenuWelcome::P2Theme => {
                let card = widget::container(
                    column![
                        widget::text(tr(
                            lang,
                            "Customize your launcher!",
                            "خصّص اللانشر الخاص بك!"
                        ))
                        .size(24)
                        .shaping(widget::text::Shaping::Advanced),
                        row![
                            widget::text(tr(lang, "Mode:", "الوضع:"))
                                .width(64)
                                .shaping(widget::text::Shaping::Advanced),
                            get_mode_selector(config)
                        ]
                        .align_y(Alignment::Center)
                        .spacing(12),
                        row![
                            widget::text(tr(lang, "Theme:", "المظهر:"))
                                .width(64)
                                .shaping(widget::text::Shaping::Advanced),
                            get_theme_selector(lang).wrap()
                        ]
                        .width(420)
                        .spacing(12),
                        widget::Space::with_height(8),
                        button_with_icon(icons::play(), tr(lang, "Continue", "متابعة"), 16)
                            .padding([10, 26])
                            .style(LauncherTheme::style_button_primary)
                            .on_press(Message::WelcomeContinueToAuth),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(14),
                )
                .padding([28, 36])
                .style(LauncherTheme::style_card_accent);

                column![
                    widget::vertical_space(),
                    center_x(card),
                    widget::vertical_space(),
                ]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            }
            MenuWelcome::P3Auth => {
                let next = Message::MScreenOpen {
                    message: None,
                    clear_selection: true,
                };
                let auth_btn = |label: &'static str, kind: AccountType| {
                    widget::button(center_x(
                        widget::text(label)
                            .size(14)
                            .shaping(widget::text::Shaping::Advanced),
                    ))
                    .padding([10, 16])
                    .width(240)
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::Account(AccountMessage::OpenMenu {
                        is_from_welcome_screen: true,
                        kind,
                    }))
                };
                let card = widget::container(
                    column![
                        widget::text(tr(lang, "Sign in to your account", "سجّل الدخول إلى حسابك"))
                            .size(22)
                            .shaping(widget::text::Shaping::Advanced),
                        widget::Space::with_height(4),
                        auth_btn(
                            tr(lang, "Login to Microsoft", "تسجيل الدخول إلى Microsoft"),
                            AccountType::Microsoft,
                        ),
                        auth_btn(
                            tr(lang, "Login to ely.by", "تسجيل الدخول إلى ely.by"),
                            AccountType::ElyBy,
                        ),
                        auth_btn(
                            tr(lang, "Login to littleskin", "تسجيل الدخول إلى littleskin"),
                            AccountType::LittleSkin,
                        ),
                        widget::Space::with_height(6),
                        widget::text(tr(lang, "OR", "أو"))
                            .size(13)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        widget::Space::with_height(4),
                        widget::text_input(
                            tr(lang, "Enter username...", "أدخل اسم المستخدم..."),
                            &config.username,
                        )
                        .width(240)
                        .padding([9, 12])
                        .on_input(|t| MainMenuMessage::UsernameSet(t).into())
                        .on_submit_maybe((!config.username.is_empty()).then(|| next.clone())),
                        widget::button(center_x(
                            widget::text(tr(lang, "Continue", "متابعة"))
                                .size(14)
                                .shaping(widget::text::Shaping::Advanced),
                        ))
                        .padding([10, 16])
                        .width(240)
                        .style(LauncherTheme::style_button_primary)
                        .on_press_maybe((!config.username.is_empty()).then(|| next.clone())),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(10),
                )
                .padding([28, 36])
                .style(LauncherTheme::style_card_accent);

                column![
                    widget::vertical_space(),
                    center_x(card),
                    widget::vertical_space(),
                ]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            }
        }
    }
}
