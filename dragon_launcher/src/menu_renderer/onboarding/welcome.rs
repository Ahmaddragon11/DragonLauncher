use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_auth::AccountType;

use crate::{
    config::LauncherConfig,
    icons,
    menu_renderer::{
        Element, button_with_icon, center_x, get_mode_selector, onboarding::x86_warning,
        settings::get_theme_selector, tr, tsubtitle,
    },
    state::{AccountMessage, MainMenuMessage, MenuWelcome, Message},
};

use super::IMG_LOGO;

impl MenuWelcome {
    pub fn view<'a>(&'a self, config: &'a LauncherConfig) -> Element<'a> {
        let lang = config.c_language();
        match self {
            MenuWelcome::P1InitialScreen => column![
                widget::vertical_space(),
                row![
                    widget::horizontal_space(),
                    widget::image(IMG_LOGO.clone()).width(160),
                    column![
                        widget::text(tr(lang, "Welcome to", "مرحبًا بك في"))
                            .size(18)
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text("DragonLauncher").size(32),
                    ]
                    .spacing(2),
                    widget::horizontal_space(),
                ]
                .align_y(Alignment::Center),
                if cfg!(target_arch = "x86") {
                    let e: Element = x86_warning().into();
                    e
                } else {
                    widget::text(tr(
                        lang,
                        "Play Minecraft your own way!",
                        "العب ماين كرافت بأسلوبك!",
                    ))
                    .size(14)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced)
                    .into()
                },
                widget::text(tr(
                    lang,
                    "DragonLauncher — by AHMADDRAGON",
                    "بواسطة AHMADDRAGON",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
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
                    .on_press(Message::WelcomeContinueToTheme),
                widget::vertical_space()
            ]
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .spacing(10)
            .into(),
            MenuWelcome::P2Theme => column![
                widget::vertical_space(),
                center_x(
                    widget::text(tr(lang, "Customize your launcher!", "خصّص اللانشر الخاص بك!"))
                        .size(24)
                        .shaping(widget::text::Shaping::Advanced),
                ),
                row![
                    widget::text(tr(lang, "Mode:", "الوضع:"))
                        .width(60)
                        .shaping(widget::text::Shaping::Advanced),
                    get_mode_selector(config)
                ]
                .align_y(Alignment::Center)
                .spacing(12),
                row![
                    widget::text(tr(lang, "Theme:", "المظهر:"))
                        .width(60)
                        .shaping(widget::text::Shaping::Advanced),
                    get_theme_selector(lang).wrap()
                ]
                .width(350)
                .spacing(12),
                widget::Space::with_height(8),
                center_x(
                    button_with_icon(icons::play(), tr(lang, "Continue", "متابعة"), 16)
                        .on_press(Message::WelcomeContinueToAuth),
                ),
                widget::vertical_space(),
            ]
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .spacing(12)
            .into(),
            MenuWelcome::P3Auth => {
                let next = Message::MScreenOpen {
                    message: None,
                    clear_selection: true,
                };
                column![
                    widget::vertical_space(),
                    center_x(
                        widget::button(center_x(tr(
                            lang,
                            "Login to Microsoft",
                            "تسجيل الدخول إلى Microsoft"
                        )))
                        .width(200)
                        .on_press(Message::Account(
                            AccountMessage::OpenMenu {
                                is_from_welcome_screen: true,
                                kind: AccountType::Microsoft
                            }
                        ))
                    ),
                    center_x(
                        widget::button(center_x(tr(
                            lang,
                            "Login to ely.by",
                            "تسجيل الدخول إلى ely.by"
                        )))
                        .width(200)
                        .on_press(Message::Account(
                            AccountMessage::OpenMenu {
                                is_from_welcome_screen: true,
                                kind: AccountType::ElyBy
                            }
                        ))
                    ),
                    center_x(
                        widget::button(center_x(tr(
                            lang,
                            "Login to littleskin",
                            "تسجيل الدخول إلى littleskin"
                        )))
                        .width(200)
                        .on_press(Message::Account(
                            AccountMessage::OpenMenu {
                                is_from_welcome_screen: true,
                                kind: AccountType::LittleSkin
                            }
                        ))
                    ),
                    widget::Space::with_height(10),
                    center_x(
                        widget::text(tr(lang, "OR", "أو"))
                            .size(13)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                    ),
                    widget::Space::with_height(10),
                    center_x(
                        widget::text_input(
                            tr(lang, "Enter username...", "أدخل اسم المستخدم..."),
                            &config.username,
                        )
                        .width(200)
                        .on_input(|t| MainMenuMessage::UsernameSet(t).into())
                        .on_submit_maybe((!config.username.is_empty()).then(|| next.clone()))
                    ),
                    center_x(
                        widget::button(center_x(tr(lang, "Continue", "متابعة")))
                            .width(200)
                            .on_press_maybe((!config.username.is_empty()).then(|| next.clone()))
                    ),
                    widget::vertical_space(),
                ]
                .spacing(10)
                .into()
            }
        }
    }
}
