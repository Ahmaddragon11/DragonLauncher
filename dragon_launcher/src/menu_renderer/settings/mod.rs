use std::sync::{LazyLock, Mutex};

use iced::{
    Alignment, Length,
    widget::{self, column, row},
};

use super::{Element, back_button, back_to_launch_screen, sidebar, sidebar_button};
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
        row![
            sidebar(
                "MenuLauncherSettings:sidebar",
                Some(
                    column![
                        back_button().on_press(back_to_launch_screen(None)),
                        Self::get_heading(config.c_language())
                    ]
                    .spacing(12)
                    .into()
                ),
                LauncherSettingsTab::ALL.iter().map(|tab| {
                    let is_selected = *tab == self.selected_tab;
                    let text = widget::text(tab.label(config.c_language()))
                        .size(15)
                        .style(move |t: &LauncherTheme| {
                            t.style_text(if is_selected {
                                Color::Mid
                            } else {
                                Color::SecondLight
                            })
                        })
                        .shaping(widget::text::Shaping::Advanced);
                    sidebar_button(
                        tab,
                        &self.selected_tab,
                        text,
                        LauncherSettingsMessage::Open(*tab).into(),
                    )
                    .into()
                })
            )
            .style(|_: &LauncherTheme| widget::container::Style {
                text_color: None,
                background: None,
                border: iced::Border::default(),
                shadow: iced::Shadow::default()
            }),
            widget::scrollable(
                self.selected_tab
                    .view(config, self, discord_connection_state)
            )
            .width(Length::Fill)
            .spacing(0)
            .style(LauncherTheme::style_scrollable_flat_dark)
        ]
        .into()
    }

    fn get_heading(lang: &str) -> widget::Row<'static, Message, LauncherTheme> {
        // `vertical_rule` has no `.height(..)` in iced 0.13, so the accent
        // bar is wrapped in a fixed-height container (same pattern as the
        // instance rows in the launch sidebar).
        let accent_bar: Element<'static> = widget::container(
            widget::vertical_rule(3)
                .style(|t: &LauncherTheme| t.style_rule(Color::Mid, 3)),
        )
        .height(24)
        .into();
        let gear_tile: Element<'static> = widget::container(icons::gear_s(20))
            .padding(4)
            .style(|t: &LauncherTheme| t.style_container_bg(6.0, Some(Color::Dark)))
            .into();

        row![
            accent_bar,
            gear_tile,
            widget::text(super::tr(lang, "Settings", "الإعدادات"))
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::Light))
                .shaping(widget::text::Shaping::Advanced)
        ]
            .align_y(Alignment::Center)
            .padding(iced::Padding {
                top: 4.0,
                right: 8.0,
                bottom: 4.0,
                left: 6.0,
            })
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
            .padding([4, 8])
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
    .spacing(6)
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
