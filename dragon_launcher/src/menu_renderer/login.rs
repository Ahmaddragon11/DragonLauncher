use iced::{
    Alignment, Length,
    widget::{self, column, row},
};

use crate::{
    icons,
    menu_renderer::tsubtitle,
    state::{AccountMessage, AccountState, MenuLoginAlternate, MenuLoginMS, Message},
};

use super::{Element, back_button_lang, button_with_icon, center_x, tr};

impl MenuLoginAlternate {
    pub fn view(&'_ self, tick_timer: usize, lang: &str) -> Element<'_> {
        if let Some(oauth) = &self.oauth {
            return self.view_oauth(oauth, lang);
        }

        let status: Element = if self.is_loading {
            let dots = ".".repeat((tick_timer % 3) + 1);
            let loading = if lang == "ar" {
                format!("جارٍ التحميل{dots}")
            } else {
                format!("Loading{dots}")
            };
            column![widget::text(loading).shaping(widget::text::Shaping::Advanced)]
                .padding(8)
                .into()
        } else {
            column![
                button_with_icon(icons::checkmark(), tr(lang, "Login", "تسجيل الدخول"), 15)
                    .padding([9, 20])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_primary)
                    .on_press(AccountMessage::AltLogin.into())
            ]
            .align_x(Alignment::Center)
            .push_maybe(
                self.is_littleskin.then_some(
                    widget::button(
                        widget::text(tr(lang, "Login with OAuth", "تسجيل الدخول عبر OAuth"))
                            .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([8, 16])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                    .on_press(Message::Account(
                        AccountMessage::LittleSkinOauthButtonClicked,
                    )),
                ),
            )
            .spacing(8)
            .into()
        };

        let padding = iced::Padding {
            top: 8.0,
            bottom: 8.0,
            right: 12.0,
            left: 12.0,
        };

        let password_input = widget::text_input(
            tr(lang, "Enter Password...", "أدخل كلمة المرور..."),
            &self.password,
        )
        .padding(padding)
        .on_input(|n| AccountMessage::AltPasswordInput(n).into());
        let password_input = if self.password.is_empty() || self.show_password {
            password_input
        } else {
            password_input.font(iced::Font::with_name("Password Asterisks"))
        };

        column![
            back_button_lang(lang).on_press(if self.is_from_welcome_screen {
                Message::WelcomeContinueToAuth
            } else {
                AccountMessage::Selected(AccountState::NEW_ACCOUNT_NAME.to_owned()).into()
            }),
            column![
                widget::text(if self.is_littleskin {
                    tr(lang, "LittleSkin Login", "تسجيل دخول LittleSkin")
                } else {
                    tr(lang, "ElyBy Login", "تسجيل دخول ElyBy")
                })
                .size(22)
                .shaping(widget::text::Shaping::Advanced),
                widget::vertical_space(),
                widget::text(tr(
                    lang,
                    "Username/Email:",
                    "اسم المستخدم/البريد الإلكتروني:"
                ))
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
                center_x(
                    widget::text_input(
                        tr(
                            lang,
                            "Enter Username/Email...",
                            "أدخل اسم المستخدم/البريد الإلكتروني..."
                        ),
                        &self.username,
                    )
                    .padding(padding)
                    .on_input(|n| AccountMessage::AltUsernameInput(n).into())
                ),
                row![
                    widget::text(tr(lang, "Password:", "كلمة المرور:"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::checkbox(tr(lang, "Show", "إظهار"), self.show_password)
                        .text_shaping(widget::text::Shaping::Advanced)
                        .size(13)
                        .text_size(12)
                        .on_toggle(|t| AccountMessage::AltShowPassword(t).into()),
                ]
                .spacing(16),
                center_x(password_input),
                widget::Column::new()
                    .push_maybe(self.otp.as_deref().map(|otp| {
                        column![
                            widget::text(tr(lang, "OTP:", "رمز OTP:"))
                                .size(12)
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text_input(tr(lang, "Enter OTP...", "أدخل رمز OTP..."), otp,)
                                .padding(padding)
                                .on_input(|n| AccountMessage::AltOtpInput(n).into()),
                        ]
                        .spacing(5)
                    }))
                    .push_maybe(
                        self.is_incorrect_password.then_some(
                            widget::text(tr(lang, "Wrong Password!", "كلمة مرور خاطئة!"))
                                .style(tsubtitle)
                                .size(12)
                                .shaping(widget::text::Shaping::Advanced),
                        )
                    ),
                status,
                widget::Space::with_height(5),
                row![
                    widget::text(tr(lang, "Or", "أو"))
                        .size(14)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::button(
                        widget::text(tr(lang, "Create an account", "إنشاء حساب"))
                            .size(14)
                            .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([6, 14])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                    .on_press(Message::CoreOpenLink(
                        if self.is_littleskin {
                            "https://littleskin.cn/auth/register"
                        } else {
                            "https://account.ely.by/register"
                        }
                        .to_owned()
                    ))
                ]
                .align_y(Alignment::Center)
                .spacing(8)
                .wrap(),
                widget::vertical_space(),
            ]
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .spacing(8)
        ]
        .padding(16)
        .into()
    }

    fn view_oauth(&'_ self, oauth: &crate::state::LittleSkinOauth, lang: &str) -> Element<'_> {
        let time_left = {
            let now = std::time::Instant::now();
            if oauth.device_code_expires_at > now {
                (oauth.device_code_expires_at - now).as_secs()
            } else {
                0
            }
        };

        let code_text = if lang == "ar" {
            format!("الرمز: {}", oauth.user_code)
        } else {
            format!("Code: {}", oauth.user_code)
        };
        let link_text = if lang == "ar" {
            format!("الرابط: {}", oauth.verification_uri)
        } else {
            format!("Link: {}", oauth.verification_uri)
        };
        let expires_text = if lang == "ar" {
            format!("ينتهي في: {time_left} ث")
        } else {
            format!("Expires in: {time_left}s")
        };
        let code_row = row![
            widget::text(code_text)
                .size(16)
                .shaping(widget::text::Shaping::Advanced),
            widget::button(
                widget::text(tr(lang, "Copy", "نسخ"))
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced)
            )
            .padding([5, 12])
            .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
            .on_press(Message::CoreCopyText(oauth.user_code.clone())),
        ]
        .align_y(Alignment::Center)
        .spacing(10);
        let url_row = row![
            widget::text(link_text)
                .size(16)
                .shaping(widget::text::Shaping::Advanced),
            widget::button(
                widget::text(tr(lang, "Open", "فتح"))
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced)
            )
            .padding([5, 12])
            .style(crate::stylesheet::styles::LauncherTheme::style_button_primary)
            .on_press(Message::CoreOpenLink(oauth.verification_uri.clone())),
        ]
        .align_y(Alignment::Center)
        .spacing(10);
        column![
            row![back_button_lang(lang).on_press(if self.is_from_welcome_screen {
                Message::WelcomeContinueToAuth
            } else {
                AccountMessage::Selected(AccountState::NEW_ACCOUNT_NAME.to_owned()).into()
            })]
            .width(Length::Fill),
            widget::vertical_space(),
            widget::text(tr(
                lang,
                "LittleSkin Device Login",
                "تسجيل دخول جهاز LittleSkin"
            ))
            .size(22)
            .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "Open this link and enter the code:",
                "افتح هذا الرابط وأدخل الرمز:"
            ))
            .size(14)
            .shaping(widget::text::Shaping::Advanced),
            widget::Space::with_height(8),
            widget::container(column![code_row, url_row].spacing(10))
                .padding(18)
                .style(crate::stylesheet::styles::LauncherTheme::style_card),
            widget::Space::with_height(8),
            widget::text(expires_text)
                .size(13)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            widget::vertical_space(),
            widget::text(tr(lang, "Waiting for login...", "بانتظار تسجيل الدخول..."))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            widget::vertical_space(),
        ]
        .padding(16)
        .width(Length::Fill)
        .push_maybe(
            // Error text is dynamic (server/API message); shaping only.
            self.device_code_error.as_ref().map(|err| {
                widget::text(err)
                    .size(14)
                    .shaping(widget::text::Shaping::Advanced)
            }),
        )
        .spacing(5)
        .align_x(Alignment::Center)
        .into()
    }
}

impl MenuLoginMS {
    pub fn view<'a>(&self, lang: &str) -> Element<'a> {
        // Code/URL values stay untranslated; only labels are localized.
        let code_text = if lang == "ar" {
            format!("الرمز: {}", self.code)
        } else {
            format!("Code: {}", self.code)
        };
        let link_text = if lang == "ar" {
            format!("الرابط: {}", self.url)
        } else {
            format!("Link: {}", self.url)
        };
        column![
            back_button_lang(lang).on_press(if self.is_from_welcome_screen {
                Message::WelcomeContinueToAuth
            } else {
                AccountMessage::Selected(AccountState::NEW_ACCOUNT_NAME.to_owned()).into()
            }),
            row![
                widget::horizontal_space(),
                column![
                    widget::vertical_space(),
                    widget::text(tr(lang, "Login to Microsoft", "تسجيل الدخول إلى Microsoft"))
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "Open this link and enter the code:",
                        "افتح هذا الرابط وأدخل الرمز:"
                    ))
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text(code_text).shaping(widget::text::Shaping::Advanced),
                    widget::button(
                        widget::text(tr(lang, "Copy", "نسخ"))
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .on_press(Message::CoreCopyText(self.code.clone())),
                    widget::text(link_text).shaping(widget::text::Shaping::Advanced),
                    widget::button(
                        widget::text(tr(lang, "Open", "فتح"))
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .on_press(Message::CoreOpenLink(self.url.clone())),
                    widget::vertical_space(),
                ]
                .spacing(5)
                .align_x(Alignment::Center),
                widget::horizontal_space()
            ]
        ]
        .padding(10)
        .into()
    }
}
