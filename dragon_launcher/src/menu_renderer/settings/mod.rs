use std::sync::{LazyLock, Mutex};

use iced::{
    Alignment, Length,
    widget::{self, column, row},
};

use super::{Element, back_button_lang, back_to_launch_screen, sidebar};
use crate::{
    config::LauncherConfig,
    icons,
    message_update::PresenceConnectionState,
    state::{LauncherSettingsMessage, LauncherSettingsTab, MenuLauncherSettings, Message},
    stylesheet::{
        color::Color,
        styles::{LauncherTheme, LauncherThemeColor},
        widgets::StyleButton,
    },
};

mod tab_about;
mod tab_game;
mod tab_launcher;
mod tab_presence;
mod tab_ui;

pub static IMG_ICED: LazyLock<widget::image::Handle> = LazyLock::new(|| {
    widget::image::Handle::from_bytes(include_bytes!("../../../../assets/iced.png").as_slice())
});

pub const PREFIX_EXPLANATION: &str =
    "Commands to add before the game launch command\nEg: prime-run/gamemoderun/mangohud";

impl MenuLauncherSettings {
    pub fn view<'a>(
        &'a self,
        config: &'a LauncherConfig,
        discord_connection_state: &Mutex<PresenceConnectionState>,
    ) -> Element<'a> {
        let lang = config.c_language();
        let nav = sidebar(
            "MenuLauncherSettings:sidebar",
            Some(
                column![
                    back_button_lang(lang).on_press(back_to_launch_screen(None)),
                    Self::get_heading(lang)
                ]
                .spacing(12)
                .into(),
            ),
            LauncherSettingsTab::ALL.iter().map(|tab| {
                let is_selected = *tab == self.selected_tab;
                let text = widget::text(tab.label(lang))
                    .size(14)
                    .shaping(widget::text::Shaping::Advanced);
                widget::container(
                    widget::button(text)
                        .padding([9, 12])
                        .width(Length::Fill)
                        .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_selected))
                        .on_press_maybe(
                            (!is_selected).then_some(LauncherSettingsMessage::Open(*tab).into()),
                        ),
                )
                .padding([2, 8])
                .width(Length::Fill)
                .into()
            }),
        )
        .width(210)
        .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark));

        let body = widget::scrollable(
            self.selected_tab
                .view(config, self, discord_connection_state),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .spacing(0)
        .style(LauncherTheme::style_scrollable_flat_dark);

        if lang == "ar" {
            row![body, nav].into()
        } else {
            row![nav, body].into()
        }
    }

    fn get_heading(lang: &str) -> widget::Row<'static, Message, LauncherTheme> {
        let gear_tile: Element<'static> = widget::container(
            icons::gear_s(18).style(|t: &LauncherTheme| widget::text::Style {
                color: Some(t.accent_primary()),
            }),
        )
        .padding(6)
        .style(LauncherTheme::style_card_inner)
        .into();

        row![
            gear_tile,
            widget::text(super::tr(lang, "Settings", "الإعدادات"))
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .padding([4, 2])
        .spacing(10)
    }
}

pub fn get_theme_selector(lang: &str) -> widget::Row<'static, Message, LauncherTheme> {
    widget::row(LauncherThemeColor::ALL.iter().map(|color| {
        widget::button(
            widget::text(color.label(lang))
                .size(13)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([6, 12])
        .style(|theme: &LauncherTheme, s| {
            LauncherTheme {
                color: *color,
                alpha: 1.0,
                ..*theme
            }
            .style_button(s, StyleButton::Round)
        })
        .on_press(LauncherSettingsMessage::ColorSchemePicked(*color).into())
        .into()
    }))
    .align_y(Alignment::Center)
    .spacing(8)
}

impl LauncherSettingsTab {
    fn view<'a>(
        &'a self,
        config: &'a LauncherConfig,
        menu: &'a MenuLauncherSettings,
        discord_connection_state: &Mutex<PresenceConnectionState>,
    ) -> Element<'a> {
        match self {
            LauncherSettingsTab::UserInterface => menu.view_ui_tab(config),
            LauncherSettingsTab::Presence => {
                menu.view_presence_tab(config, discord_connection_state)
            }
            LauncherSettingsTab::Launcher => menu.view_launcher_tab(config),
            LauncherSettingsTab::Game => menu.view_game_tab(config),
            LauncherSettingsTab::About => tab_about::view(config.c_language()),
        }
        .into()
    }
}
