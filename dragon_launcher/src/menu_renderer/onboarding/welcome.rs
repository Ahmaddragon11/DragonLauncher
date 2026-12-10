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
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text("DragonLauncher").size(32),
                    ],
                    widget::horizontal_space(),
                ]
                .align_y(Alignment::Center),
                if cfg!(target_arch = "x86") {
                    let e: Element = x86_warning().into();
                    e
                } else {
                    widget::text(tr(lang, "Play Minecraft your own way!", "العب ماين كرافت بأسلوبك!"))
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
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Mods Store · Instances · Old Minecraft Versions",
                    "متجر المودات · النسخ · إصدارات ماين كرافت القديمة",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(2),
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
                        .shaping(widget::text::Shaping::Advanced),
                    get_mode_selector(config)
                ]
                .align_y(Alignment::Center)
                .spacing(10),
                row![
                    widget::Space::with_width(20),
                    widget::text(tr(lang, "Theme:", "المظهر:"))
                        .shaping(widget::text::Shaping::Advanced),
                    get_theme_selector(lang).wrap()
                ]
                .width(350)
                .spacing(10),
                widget::Space::with_height(5),
                center_x(widget::button(tr(lang, "Continue", "متابعة")).on_press(Message::WelcomeContinueToAuth)),
                widget::vertical_space(),
            ]
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .spacing(10)
            .into(),
            MenuWelcome::P3Auth => {
                let next = Message::MScreenOpen {
                    message: None,
                    clear_selection: true,
                };
                column![
                    widget::vertical_space(),
                    center_x(
                        widget::button(tr(lang, "Login to Microsoft", "تسجيل الدخول إلى Microsoft")).on_press(Message::Account(
                            AccountMessage::OpenMenu {
                                is_from_welcome_screen: true,
                                kind: AccountType::Microsoft
                            }
                        ))
                    ),
                    center_x(widget::button(tr(lang, "Login to ely.by", "تسجيل الدخول إلى ely.by")).on_press(Message::Account(
                        AccountMessage::OpenMenu {
                            is_from_welcome_screen: true,
                            kind: AccountType::ElyBy
                        }
                    ))),
                    center_x(
                        widget::button(tr(lang, "Login to littleskin", "تسجيل الدخول إلى littleskin")).on_press(Message::Account(
                            AccountMessage::OpenMenu {
                                is_from_welcome_screen: true,
                                kind: AccountType::LittleSkin
                            }
                        ))
                    ),
                    widget::Space::with_height(7),
                    center_x(
                        widget::text(tr(lang, "OR", "أو"))
                            .size(20)
                            .shaping(widget::text::Shaping::Advanced),
                    ),
                    widget::Space::with_height(7),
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
                .spacing(5)
                .into()
            }
        }
    }
}
