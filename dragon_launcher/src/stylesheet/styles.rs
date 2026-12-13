use std::f32;
use std::{fmt::Display, str::FromStr};

use iced::gradient::{ColorStop, Linear};
use iced::widget::container::Style;
use iced::widget::scrollable::Rail;
use iced::{Background, Border, Gradient, Radians, widget};
use ql_core::err;
use serde::{Deserialize, Serialize};

use crate::stylesheet::color::{
    ADWAITA_DARK, ADWAITA_LIGHT, DRAGON_AURORA_DARK, DRAGON_AURORA_LIGHT,
};

use super::{
    color::{
        BLOOD_MOON, BROWN, CATPPUCCIN, Color, DRAGON_EMBER_DARK, DRAGON_EMBER_LIGHT, HALLOWEEN,
        JADE_DRAGON, OBSIDIAN_CYAN, SKY_BLUE, TEAL, VOID_VIOLET,
    },
    widgets::{IsFlat, StyleButton, StyleScrollable},
};

pub const BORDER_WIDTH: f32 = 1.0;
pub const BORDER_RADIUS: f32 = 10.0;

#[derive(Serialize, Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum LauncherThemeColor {
    Brown,
    #[serde(rename = "Sky Blue")]
    SkyBlue,
    Catppuccin,
    Teal,
    Halloween,
    #[serde(rename = "Jade Dragon")]
    JadeDragon,
    #[serde(rename = "Obsidian Cyan")]
    ObsidianCyan,
    #[serde(rename = "Void Violet")]
    VoidViolet,
    #[serde(rename = "Blood Moon")]
    BloodMoon,
    Adwaita,
    Purple,
    #[default]
    #[serde(other)]
    DragonAurora,
}

impl LauncherThemeColor {
    pub const ALL: &'static [Self] = &[
        Self::DragonAurora,
        Self::Purple,
        Self::JadeDragon,
        Self::ObsidianCyan,
        Self::VoidViolet,
        Self::BloodMoon,
        Self::Brown,
        Self::SkyBlue,
        Self::Catppuccin,
        Self::Teal,
        Self::Halloween,
        Self::Adwaita,
    ];

    pub fn label(self, lang: &str) -> &'static str {
        if lang != "ar" {
            return match self {
                LauncherThemeColor::DragonAurora => "Dragon Aurora",
                LauncherThemeColor::Brown => "Brown",
                LauncherThemeColor::Purple => "Dragon Ember",
                LauncherThemeColor::SkyBlue => "Sky Blue",
                LauncherThemeColor::Catppuccin => "Catppuccin",
                LauncherThemeColor::Teal => "Teal",
                LauncherThemeColor::Halloween => "Halloween",
                LauncherThemeColor::JadeDragon => "Jade Dragon",
                LauncherThemeColor::ObsidianCyan => "Obsidian Cyan",
                LauncherThemeColor::VoidViolet => "Void Violet",
                LauncherThemeColor::BloodMoon => "Blood Moon",
                LauncherThemeColor::Adwaita => "Adwaita",
            };
        }
        match self {
            LauncherThemeColor::DragonAurora => "شفق التنين",
            LauncherThemeColor::Brown => "بني",
            LauncherThemeColor::Purple => "جمرة التنين",
            LauncherThemeColor::SkyBlue => "أزرق سماوي",
            LauncherThemeColor::Catppuccin => "كاتبوتشين",
            LauncherThemeColor::Teal => "مخضرّ",
            LauncherThemeColor::Halloween => "الهالوين",
            LauncherThemeColor::JadeDragon => "يشم التنين",
            LauncherThemeColor::ObsidianCyan => "سماوي الأوبسيديان",
            LauncherThemeColor::VoidViolet => "بنفسجي الفراغ",
            LauncherThemeColor::BloodMoon => "قمر الدم",
            LauncherThemeColor::Adwaita => "أدويتا",
        }
    }
}

impl Display for LauncherThemeColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            LauncherThemeColor::DragonAurora => "Dragon Aurora",
            LauncherThemeColor::Brown => "Brown",
            LauncherThemeColor::Purple => "Dragon Ember",
            LauncherThemeColor::SkyBlue => "Sky Blue",
            LauncherThemeColor::Catppuccin => "Catppuccin",
            LauncherThemeColor::Teal => "Teal",
            LauncherThemeColor::Halloween => "Halloween",
            LauncherThemeColor::JadeDragon => "Jade Dragon",
            LauncherThemeColor::ObsidianCyan => "Obsidian Cyan",
            LauncherThemeColor::VoidViolet => "Void Violet",
            LauncherThemeColor::BloodMoon => "Blood Moon",
            LauncherThemeColor::Adwaita => "Adwaita",
        })
    }
}

impl FromStr for LauncherThemeColor {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "Dragon Aurora" | "DragonAurora" => LauncherThemeColor::DragonAurora,
            "Brown" => LauncherThemeColor::Brown,
            "Purple" | "Dragon Ember" => LauncherThemeColor::Purple,
            "Sky Blue" => LauncherThemeColor::SkyBlue,
            "Catppuccin" => LauncherThemeColor::Catppuccin,
            "Teal" => LauncherThemeColor::Teal,
            "Halloween" => LauncherThemeColor::Halloween,
            "Jade Dragon" => LauncherThemeColor::JadeDragon,
            "Obsidian Cyan" => LauncherThemeColor::ObsidianCyan,
            "Void Violet" => LauncherThemeColor::VoidViolet,
            "Blood Moon" => LauncherThemeColor::BloodMoon,
            "Adwaita" => LauncherThemeColor::Adwaita,
            _ => {
                err!("Unknown style: {s:?}");
                LauncherThemeColor::default()
            }
        })
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug, PartialEq, Eq)]
pub enum LauncherThemeLightness {
    Light,
    #[default]
    Dark,
    #[serde(other)]
    Auto,
}

impl LauncherThemeLightness {
    pub const ALL: &[Self] = &[Self::Light, Self::Dark, Self::Auto];
}
impl Display for LauncherThemeLightness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            LauncherThemeLightness::Light => "Light",
            LauncherThemeLightness::Dark => "Dark",
            LauncherThemeLightness::Auto => "Auto",
        })
    }
}

#[derive(Clone, Default, Debug)]
pub struct LauncherTheme {
    pub lightness: LauncherThemeLightness,
    pub color: LauncherThemeColor,
    pub alpha: f32,
    pub system_dark_mode: bool,
}

impl LauncherTheme {
    pub fn is_light(&self) -> bool {
        match self.lightness {
            LauncherThemeLightness::Light => true,
            LauncherThemeLightness::Dark => false,
            LauncherThemeLightness::Auto => !self.system_dark_mode,
        }
    }

    pub fn get(&self, color: Color) -> iced::Color {
        let (palette, color) = self.get_base(color);
        palette.get(color)
    }

    fn get_base(&self, mut color: Color) -> (&super::color::Palette, Color) {
        if let LauncherThemeColor::DragonAurora = self.color {
            return (
                if self.is_light() {
                    &DRAGON_AURORA_LIGHT
                } else {
                    &DRAGON_AURORA_DARK
                },
                color,
            );
        }

        if self.is_light() {
            if let Color::ExtraDark = color {
                color = Color::Dark;
            } else if let Color::Dark = color {
                color = Color::ExtraDark;
            }
        }

        if let LauncherThemeColor::Adwaita = self.color {
            (
                if self.is_light() {
                    &ADWAITA_LIGHT
                } else {
                    &ADWAITA_DARK
                },
                color,
            )
        } else {
            (
                if let LauncherThemeColor::Purple = self.color {
                    if self.is_light() {
                        &DRAGON_EMBER_LIGHT
                    } else {
                        &DRAGON_EMBER_DARK
                    }
                } else {
                    self.get_palette()
                },
                if self.is_light() {
                    color.invert()
                } else {
                    color
                },
            )
        }
    }

    fn get_palette(&self) -> &super::color::Palette {
        match self.color {
            LauncherThemeColor::DragonAurora => unreachable!(),
            LauncherThemeColor::Brown => &BROWN,
            LauncherThemeColor::Purple => unreachable!(),
            LauncherThemeColor::SkyBlue => &SKY_BLUE,
            LauncherThemeColor::Catppuccin => &CATPPUCCIN,
            LauncherThemeColor::Teal => &TEAL,
            LauncherThemeColor::Halloween => &HALLOWEEN,
            LauncherThemeColor::JadeDragon => &JADE_DRAGON,
            LauncherThemeColor::ObsidianCyan => &OBSIDIAN_CYAN,
            LauncherThemeColor::VoidViolet => &VOID_VIOLET,
            LauncherThemeColor::BloodMoon => &BLOOD_MOON,
            LauncherThemeColor::Adwaita => unreachable!(),
        }
    }

    pub fn get_bg(&self, color: Color) -> iced::Background {
        iced::Background::Color(self.get(color))
    }

    pub fn get_border(&self, color: Color) -> Border {
        iced::Border {
            color: self.get(color),
            width: BORDER_WIDTH,
            radius: BORDER_RADIUS.into(),
        }
    }

    fn get_border_sharp(&self, color: Color) -> Border {
        let (palette, color) = self.get_base(color);
        Border {
            color: palette.get(color),
            width: 0.0,
            radius: 0.0.into(),
        }
    }

    fn get_border_style(&self, style: &impl IsFlat, color: Color) -> Border {
        let sides = style.get_4_sides();
        if sides.into_iter().any(|n| n) {
            let mut b = self.get_border(color);
            b.radius = iced::border::Radius {
                top_left: radius(sides[0]),
                top_right: radius(sides[1]),
                bottom_right: radius(sides[2]),
                bottom_left: radius(sides[3]),
            };
            b
        } else if style.is_flat() {
            self.get_border_sharp(color)
        } else {
            self.get_border(color)
        }
    }

    fn style_scrollable_active(&self, style: StyleScrollable) -> widget::scrollable::Style {
        let background = match style {
            StyleScrollable::Round | StyleScrollable::FlatDark => None,
            StyleScrollable::FlatExtraDark => Some(self.get_bg(Color::ExtraDark)),
        };

        let border = self.get_border_style(
            &style,
            match style {
                StyleScrollable::Round | StyleScrollable::FlatDark => Color::SecondDark,
                StyleScrollable::FlatExtraDark => Color::Dark,
            },
        );

        let rail = Rail {
            background,
            border,
            scroller: widget::scrollable::Scroller {
                color: mix(self.get(Color::Mid), self.get(Color::SecondDark)),
                border: self.get_border(Color::SecondDark),
            },
        };
        widget::scrollable::Style {
            container: Style {
                text_color: None,
                background,
                border,
                shadow: iced::Shadow::default(),
            },
            gap: None,
            vertical_rail: rail,
            horizontal_rail: rail,
        }
    }

    fn style_scrollable_hovered(
        &self,
        style: StyleScrollable,
        vertical_hovered: bool,
        horizontal_hovered: bool,
    ) -> widget::scrollable::Style {
        let background = match style {
            StyleScrollable::Round | StyleScrollable::FlatDark => None,
            StyleScrollable::FlatExtraDark => Some(self.get_bg(Color::ExtraDark)),
        };
        let border = self.get_border_style(
            &style,
            match style {
                StyleScrollable::Round | StyleScrollable::FlatDark => Color::SecondDark,
                StyleScrollable::FlatExtraDark => Color::Dark,
            },
        );

        let vertical_rail = self.s_scrollable_rail_hovered(background, border, vertical_hovered);
        let horizontal_rail =
            self.s_scrollable_rail_hovered(background, border, horizontal_hovered);

        widget::scrollable::Style {
            container: self.s_scrollable_get_container(background, border),
            vertical_rail,
            horizontal_rail,
            gap: None,
        }
    }

    fn s_scrollable_rail_hovered(
        &self,
        background: Option<iced::Background>,
        border: Border,
        hovered: bool,
    ) -> Rail {
        Rail {
            background,
            border,
            scroller: widget::scrollable::Scroller {
                color: if hovered {
                    self.get(Color::Mid)
                } else {
                    self.get(Color::SecondDark)
                },
                border: self.get_border(Color::SecondDark),
            },
        }
    }

    fn style_scrollable_dragged(
        &self,
        style: StyleScrollable,
        is_vertical_scrollbar_dragged: bool,
        is_horizontal_scrollbar_dragged: bool,
    ) -> widget::scrollable::Style {
        let background = match style {
            StyleScrollable::Round | StyleScrollable::FlatDark => None,
            StyleScrollable::FlatExtraDark => Some(self.get_bg(Color::ExtraDark)),
        };

        let border = self.get_border_style(
            &style,
            match style {
                StyleScrollable::Round => Color::Mid,
                StyleScrollable::FlatDark => Color::SecondDark,
                StyleScrollable::FlatExtraDark => Color::Dark,
            },
        );

        let rail = |dragged| Rail {
            background,
            border,
            scroller: widget::scrollable::Scroller {
                color: if dragged {
                    self.get(Color::SecondLight)
                } else {
                    mix(self.get(Color::Mid), self.get(Color::SecondDark))
                },
                border: self.get_border(Color::SecondDark),
            },
        };

        widget::scrollable::Style {
            container: self.s_scrollable_get_container(background, border),
            vertical_rail: rail(is_vertical_scrollbar_dragged),
            horizontal_rail: rail(is_horizontal_scrollbar_dragged),
            gap: None,
        }
    }

    fn s_scrollable_get_container(
        &self,
        background: Option<iced::Background>,
        border: Border,
    ) -> Style {
        Style {
            text_color: None,
            background,
            border,
            shadow: iced::Shadow::default(),
        }
    }

    pub fn style_rule(&self, color: Color, thickness: u16) -> widget::rule::Style {
        widget::rule::Style {
            color: self.get(color),
            width: thickness,
            radius: 0.into(),
            fill_mode: widget::rule::FillMode::Full,
        }
    }

    pub fn style_container_normal(&self) -> Style {
        Style {
            border: self.get_border(Color::SecondDark),
            ..Default::default()
        }
    }

    pub fn style_container_sharp_box(&self, width: f32, color: Color) -> Style {
        self.style_container_round_box(width, color, 0.0)
    }

    pub fn style_container_round_box(&self, width: f32, color: Color, radius: f32) -> Style {
        Style {
            border: {
                Border {
                    color: self.get(Color::SecondDark),
                    width,
                    radius: radius.into(),
                }
            },
            background: Some(self.get_bg(color)),
            ..Default::default()
        }
    }

    pub fn style_container_bg_semiround(
        &self,
        radii: [bool; 4],
        color: Option<(Color, f32)>,
    ) -> Style {
        Style {
            border: {
                Border {
                    color: self.get(Color::Mid),
                    width: 0.0,
                    radius: get_radius_semi(radii),
                }
            },
            background: Some(
                color.map_or(self.get_bg_color(), |(c, a)| self.get_bg(c).scale_alpha(a)),
            ),
            ..Default::default()
        }
    }

    pub fn style_container_bg(&self, radius: f32, color: Option<Color>) -> Style {
        Style {
            border: {
                Border {
                    color: self.get(Color::Mid),
                    width: 0.0,
                    radius: radius.into(),
                }
            },
            background: Some(color.map_or(self.get_bg_color(), |n| self.get_bg(n))),
            ..Default::default()
        }
    }

    fn get_bg_color(&self) -> iced::Background {
        let top = if let LauncherThemeColor::Adwaita = self.color {
            self.get(Color::Dark)
        } else {
            self.get(Color::ExtraDark)
        }
        .scale_alpha(self.alpha);
        let bottom = mix(self.get(Color::ExtraDark), self.get(Color::Dark)).scale_alpha(self.alpha);

        self.gradient_raw(Radians(0.25), [(0.0, top), (1.0, bottom)])
    }

    pub fn style_scrollable_round(
        &self,
        status: widget::scrollable::Status,
    ) -> widget::scrollable::Style {
        self.style_scrollable(status, StyleScrollable::Round)
    }

    pub fn style_scrollable_flat_extra_dark(
        &self,
        status: widget::scrollable::Status,
    ) -> widget::scrollable::Style {
        self.style_scrollable(status, StyleScrollable::FlatExtraDark)
    }

    pub fn style_scrollable_flat_dark(
        &self,
        status: widget::scrollable::Status,
    ) -> widget::scrollable::Style {
        self.style_scrollable(status, StyleScrollable::FlatDark)
    }

    fn style_scrollable(
        &self,
        status: widget::scrollable::Status,
        style: StyleScrollable,
    ) -> widget::scrollable::Style {
        match status {
            widget::scrollable::Status::Active => self.style_scrollable_active(style),
            widget::scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
            } => self.style_scrollable_hovered(
                style,
                is_vertical_scrollbar_hovered,
                is_horizontal_scrollbar_hovered,
            ),
            widget::scrollable::Status::Dragged {
                is_horizontal_scrollbar_dragged,
                is_vertical_scrollbar_dragged,
            } => self.style_scrollable_dragged(
                style,
                is_vertical_scrollbar_dragged,
                is_horizontal_scrollbar_dragged,
            ),
        }
    }

    pub fn style_rule_default(&self) -> widget::rule::Style {
        self.style_rule(Color::SecondDark, 1)
    }

    pub fn style_checkbox(
        &self,
        status: widget::checkbox::Status,
        text_color: Option<Color>,
    ) -> widget::checkbox::Style {
        let text_color = text_color.map(|n| self.get(n));
        let p = self.accent_primary();
        let box_border = |col: iced::Color| Border {
            color: col,
            width: 1.25,
            radius: 5.0.into(),
        };
        match status {
            widget::checkbox::Status::Active { is_checked } => widget::checkbox::Style {
                background: if is_checked {
                    Background::Color(p)
                } else {
                    Background::Color(self.get(Color::ExtraDark).scale_alpha(0.8))
                },
                icon_color: if is_checked {
                    iced::Color::from_rgb8(0x08, 0x0c, 0x16)
                } else {
                    self.get(Color::Light)
                },
                border: box_border(if is_checked {
                    p
                } else {
                    self.get(Color::SecondDark)
                }),
                text_color,
            },
            widget::checkbox::Status::Hovered { is_checked } => widget::checkbox::Style {
                background: if is_checked {
                    Background::Color(mix(p, iced::Color::WHITE))
                } else {
                    Background::Color(self.get(Color::SecondDark))
                },
                icon_color: if is_checked {
                    iced::Color::from_rgb8(0x08, 0x0c, 0x16)
                } else {
                    self.get(Color::White)
                },
                border: box_border(p),
                text_color,
            },
            widget::checkbox::Status::Disabled { is_checked } => widget::checkbox::Style {
                background: if is_checked {
                    self.get_bg(Color::SecondLight)
                } else {
                    self.get_bg(Color::ExtraDark)
                },
                icon_color: if is_checked {
                    self.get(Color::ExtraDark)
                } else {
                    self.get(Color::SecondLight)
                },
                border: box_border(self.get(Color::SecondDark)),
                text_color,
            },
        }
    }

    /// Primary accent color for gradient CTAs, active rings, and highlights.
    pub fn accent_primary(&self) -> iced::Color {
        match self.color {
            LauncherThemeColor::DragonAurora => {
                if self.is_light() {
                    iced::Color::from_rgb8(0x06, 0x94, 0xb2)
                } else {
                    iced::Color::from_rgb8(0x22, 0xd3, 0xee)
                }
            }
            _ => self.get(Color::Mid),
        }
    }

    /// Secondary accent color paired with `accent_primary` in dual-tone gradients.
    pub fn accent_secondary(&self) -> iced::Color {
        match self.color {
            LauncherThemeColor::DragonAurora => {
                if self.is_light() {
                    iced::Color::from_rgb8(0x6d, 0x28, 0xd9)
                } else {
                    iced::Color::from_rgb8(0x8b, 0x5c, 0xf6)
                }
            }
            LauncherThemeColor::ObsidianCyan => iced::Color::from_rgb8(0x63, 0x66, 0xf1),
            LauncherThemeColor::Purple => iced::Color::from_rgb8(0xef, 0x44, 0x44),
            LauncherThemeColor::JadeDragon => iced::Color::from_rgb8(0x10, 0xb9, 0x81),
            LauncherThemeColor::VoidViolet => iced::Color::from_rgb8(0xec, 0x48, 0x99),
            LauncherThemeColor::BloodMoon => iced::Color::from_rgb8(0xf9, 0x73, 0x16),
            _ => mix(self.get(Color::Mid), self.get(Color::SecondLight)),
        }
    }

    /// Warm gold/amber accent (CurseForge, download counts, offline indicator).
    pub fn accent_amber(&self) -> iced::Color {
        if self.is_light() {
            iced::Color::from_rgb8(0xd9, 0x77, 0x06)
        } else {
            iced::Color::from_rgb8(0xf5, 0x9e, 0x0b)
        }
    }

    /// Emerald green semantic status color (online, ready, running).
    pub fn accent_green(&self) -> iced::Color {
        if self.is_light() {
            iced::Color::from_rgb8(0x15, 0x80, 0x3d)
        } else {
            iced::Color::from_rgb8(0x22, 0xc5, 0x5e)
        }
    }

    /// Crimson semantic color for destructive or stop actions.
    pub fn accent_danger(&self) -> iced::Color {
        iced::Color::from_rgb8(0xef, 0x44, 0x44)
    }

    /// Elevated glassmorphic section card.
    pub fn style_card(&self) -> Style {
        let top = mix(self.get(Color::Dark), self.get(Color::SecondDark)).scale_alpha(0.72);
        let bottom = self.get(Color::Dark).scale_alpha(0.88);
        let border_col = mix(self.get(Color::SecondDark), self.accent_primary()).scale_alpha(0.32);
        Style {
            text_color: Some(self.get(Color::Light)),
            background: Some(self.gradient_raw(Radians(0.0), [(0.0, top), (1.0, bottom)])),
            border: Border {
                color: border_col,
                width: 1.0,
                radius: 14.0.into(),
            },
            shadow: iced::Shadow {
                color: iced::Color::from_rgba(0.0, 0.0, 0.0, if self.is_light() { 0.08 } else { 0.35 }),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 14.0,
            },
        }
    }

    /// Featured hero / pinned glass card with glowing cyan-violet accent border.
    pub fn style_card_accent(&self) -> Style {
        let top = mix(self.get(Color::SecondDark), self.get(Color::Dark)).scale_alpha(0.86);
        let bottom = mix(self.get(Color::Dark), self.get(Color::ExtraDark)).scale_alpha(0.94);
        let border_col = mix(self.accent_primary(), self.accent_secondary()).scale_alpha(0.65);
        Style {
            text_color: Some(self.get(Color::Light)),
            background: Some(self.gradient_raw(Radians(0.35), [(0.0, top), (1.0, bottom)])),
            border: Border {
                color: border_col,
                width: 1.25,
                radius: 16.0.into(),
            },
            shadow: iced::Shadow {
                color: self.accent_primary().scale_alpha(if self.is_light() { 0.12 } else { 0.16 }),
                offset: iced::Vector::new(0.0, 6.0),
                blur_radius: 20.0,
            },
        }
    }

    /// Nested glass tile / chip surface inside a card.
    pub fn style_card_inner(&self) -> Style {
        Style {
            text_color: Some(self.get(Color::Light)),
            background: Some(Background::Color(self.get(Color::ExtraDark).scale_alpha(0.75))),
            border: Border {
                color: self.get(Color::SecondDark).scale_alpha(0.75),
                width: 1.0,
                radius: 10.0.into(),
            },
            shadow: iced::Shadow::default(),
        }
    }

    /// Translucent cyan-accent pill badge (e.g. `Fabric Client`, mod tags).
    pub fn style_badge(&self) -> Style {
        let primary = self.accent_primary();
        Style {
            text_color: Some(if self.is_light() {
                primary
            } else {
                mix(primary, iced::Color::WHITE)
            }),
            background: Some(Background::Color(primary.scale_alpha(0.14))),
            border: Border {
                color: primary.scale_alpha(0.45),
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow::default(),
        }
    }

    /// Translucent violet-accent pill badge (e.g. category tags, loader tags).
    pub fn style_badge_violet(&self) -> Style {
        let sec = self.accent_secondary();
        Style {
            text_color: Some(if self.is_light() {
                sec
            } else {
                mix(sec, iced::Color::WHITE)
            }),
            background: Some(Background::Color(sec.scale_alpha(0.16))),
            border: Border {
                color: sec.scale_alpha(0.45),
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow::default(),
        }
    }

    /// Warm amber badge (offline indicator, CurseForge, warnings).
    pub fn style_badge_amber(&self) -> Style {
        let amber = self.accent_amber();
        Style {
            text_color: Some(amber),
            background: Some(Background::Color(amber.scale_alpha(0.14))),
            border: Border {
                color: amber.scale_alpha(0.45),
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow::default(),
        }
    }

    /// Emerald green badge (running / ready status).
    pub fn style_badge_green(&self) -> Style {
        let green = self.accent_green();
        Style {
            text_color: Some(green),
            background: Some(Background::Color(green.scale_alpha(0.14))),
            border: Border {
                color: green.scale_alpha(0.45),
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow::default(),
        }
    }

    /// Crimson gradient CTA button (`Kill`, `Stop`, `Delete`, `Uninstall`).
    pub fn style_button_danger(&self, status: widget::button::Status) -> widget::button::Style {
        let c1 = iced::Color::from_rgb8(0xdc, 0x26, 0x26);
        let c2 = iced::Color::from_rgb8(0x99, 0x1b, 0x1b);
        let hover1 = iced::Color::from_rgb8(0xef, 0x44, 0x44);
        let hover2 = iced::Color::from_rgb8(0xb9, 0x1c, 0x1c);
        match status {
            widget::button::Status::Active => widget::button::Style {
                background: Some(self.gradient_raw(Radians(f32::consts::FRAC_PI_2), [(0.0, c1), (1.0, c2)])),
                text_color: iced::Color::WHITE,
                border: Border {
                    color: iced::Color::from_rgba(0xf8 as f32 / 255.0, 0x71 as f32 / 255.0, 0x71 as f32 / 255.0, 0.55),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: c1.scale_alpha(0.28),
                    offset: iced::Vector::new(0.0, 3.0),
                    blur_radius: 10.0,
                },
            },
            widget::button::Status::Hovered => widget::button::Style {
                background: Some(self.gradient_raw(Radians(f32::consts::FRAC_PI_2), [(0.0, hover1), (1.0, hover2)])),
                text_color: iced::Color::WHITE,
                border: Border {
                    color: iced::Color::from_rgb8(0xfc, 0xa5, 0xa5),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: hover1.scale_alpha(0.42),
                    offset: iced::Vector::new(0.0, 4.0),
                    blur_radius: 14.0,
                },
            },
            widget::button::Status::Pressed => widget::button::Style {
                background: Some(Background::Color(c2)),
                text_color: iced::Color::WHITE,
                border: Border {
                    color: hover1,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
            widget::button::Status::Disabled => widget::button::Style {
                background: Some(Background::Color(c2.scale_alpha(0.35))),
                text_color: iced::Color::from_rgba(1.0, 1.0, 1.0, 0.5),
                border: Border {
                    color: c2.scale_alpha(0.4),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
        }
    }

    /// Smooth 0.0..=1.0 sinusoidal pulse wave driven by `tick_timer` for subtle UI animations.
    #[must_use]
    pub fn pulse_wave(tick_timer: usize) -> f32 {
        ((tick_timer as f32 * 0.28).sin() * 0.5 + 0.5).clamp(0.0, 1.0)
    }

    /// Animated 3-dot wave indicator for launching/downloading/loading states.
    #[must_use]
    pub fn anim_wave_dots(tick_timer: usize) -> &'static str {
        match (tick_timer / 2) % 3 {
            0 => "● ○ ○",
            1 => "○ ● ○",
            _ => "○ ○ ●",
        }
    }

    /// Animated pulsing accent card (used for Update Ready prompt and active highlights).
    pub fn style_card_pulse(&self, phase: f32) -> widget::container::Style {
        let mut style = self.style_card_accent();
        let glow_alpha = 0.28 + phase * 0.42;
        style.border.color = self.accent_primary().scale_alpha(0.45 + phase * 0.45);
        style.border.width = 1.2 + phase * 0.5;
        style.shadow = iced::Shadow {
            color: self.accent_primary().scale_alpha(glow_alpha * 0.45),
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 12.0 + phase * 10.0,
        };
        style
    }

    /// Animated breathing emerald badge (used for active Running instance indicator).
    #[allow(dead_code)]
    pub fn style_badge_green_pulse(&self, phase: f32) -> widget::container::Style {
        let mut style = self.style_badge_green();
        let g = self.accent_green();
        style.border.color = g.scale_alpha(0.35 + phase * 0.55);
        style.shadow = iced::Shadow {
            color: g.scale_alpha(0.15 + phase * 0.3),
            offset: iced::Vector::new(0.0, 0.0),
            blur_radius: 6.0 + phase * 8.0,
        };
        style
    }

    /// Signature glowing cyan→violet gradient button with animated breathing aura.
    pub fn style_button_primary_pulse(
        &self,
        status: widget::button::Status,
        phase: f32,
    ) -> widget::button::Style {
        let mut style = self.style_button_primary(status);
        if matches!(status, widget::button::Status::Active) {
            let p = self.accent_primary();
            style.border.color = p.scale_alpha(0.65 + phase * 0.35);
            style.shadow = iced::Shadow {
                color: p.scale_alpha(0.22 + phase * 0.28),
                offset: iced::Vector::new(0.0, 3.0),
                blur_radius: 10.0 + phase * 10.0,
            };
        }
        style
    }

    /// Signature glowing cyan→violet gradient button (`+ New Instance`, `Play`, `Install`, `Choose Skin`).
    pub fn style_button_primary(&self, status: widget::button::Status) -> widget::button::Style {
        let p = self.accent_primary();
        let s = self.accent_secondary();
        // Richer saturated start stop so white text always pops cleanly
        let p_deep = if self.is_light() {
            p
        } else {
            iced::Color::from_rgb(p.r * 0.72, p.g * 0.80, p.b * 0.92)
        };
        let p_bright = mix(p, iced::Color::WHITE);
        let s_bright = mix(s, iced::Color::WHITE);

        match status {
            widget::button::Status::Active => widget::button::Style {
                background: Some(self.gradient_raw(
                    Radians(f32::consts::FRAC_PI_2),
                    [(0.0, p_deep), (1.0, s)],
                )),
                text_color: iced::Color::WHITE,
                border: Border {
                    color: p.scale_alpha(0.75),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: p.scale_alpha(0.28),
                    offset: iced::Vector::new(0.0, 3.0),
                    blur_radius: 12.0,
                },
            },
            widget::button::Status::Hovered => widget::button::Style {
                background: Some(self.gradient_raw(
                    Radians(f32::consts::FRAC_PI_2),
                    [(0.0, p), (1.0, mix(s, s_bright))],
                )),
                text_color: iced::Color::WHITE,
                border: Border {
                    color: p_bright,
                    width: 1.25,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: p.scale_alpha(0.45),
                    offset: iced::Vector::new(0.0, 4.0),
                    blur_radius: 16.0,
                },
            },
            widget::button::Status::Pressed => widget::button::Style {
                background: Some(self.gradient_raw(
                    Radians(f32::consts::FRAC_PI_2),
                    [(0.0, mix(p_deep, self.get(Color::Dark))), (1.0, mix(s, self.get(Color::Dark)))],
                )),
                text_color: iced::Color::WHITE,
                border: Border {
                    color: p,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
            widget::button::Status::Disabled => widget::button::Style {
                background: Some(Background::Color(self.get(Color::SecondDark).scale_alpha(0.55))),
                text_color: self.get(Color::SecondLight),
                border: Border {
                    color: self.get(Color::SecondDark),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
        }
    }

    /// Translucent obsidian glass secondary button (`Mods`, `Files`, `Edit Notes`, toolbar icons, `< Back`).
    pub fn style_button_glass(&self, status: widget::button::Status) -> widget::button::Style {
        let p = self.accent_primary();
        let base = mix(self.get(Color::Dark), self.get(Color::SecondDark));
        match status {
            widget::button::Status::Active => widget::button::Style {
                background: Some(Background::Color(base.scale_alpha(0.75))),
                text_color: self.get(Color::White),
                border: Border {
                    color: mix(self.get(Color::SecondDark), p).scale_alpha(0.35),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
            widget::button::Status::Hovered => widget::button::Style {
                background: Some(Background::Color(mix(base, p).scale_alpha(0.28))),
                text_color: self.get(Color::White),
                border: Border {
                    color: p.scale_alpha(0.75),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: p.scale_alpha(0.18),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
            },
            widget::button::Status::Pressed => widget::button::Style {
                background: Some(Background::Color(p.scale_alpha(0.22))),
                text_color: self.get(Color::White),
                border: Border {
                    color: p,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
            widget::button::Status::Disabled => widget::button::Style {
                background: Some(Background::Color(self.get(Color::Dark).scale_alpha(0.4))),
                text_color: self.get(Color::SecondLight).scale_alpha(0.6),
                border: Border {
                    color: self.get(Color::SecondDark).scale_alpha(0.4),
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
        }
    }

    /// Selectable pill/chip button (active sidebar item, performance presets, resolution filters, Modrinth toggle).
    pub fn style_button_pill(
        &self,
        status: widget::button::Status,
        selected: bool,
    ) -> widget::button::Style {
        let p = self.accent_primary();
        let s = self.accent_secondary();
        if selected {
            let bg = self.gradient_raw(
                Radians(f32::consts::FRAC_PI_2),
                [(0.0, p.scale_alpha(0.22)), (1.0, s.scale_alpha(0.22))],
            );
            widget::button::Style {
                background: Some(bg),
                text_color: self.get(Color::White),
                border: Border {
                    color: p.scale_alpha(0.85),
                    width: 1.25,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: p.scale_alpha(0.20),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
            }
        } else {
            self.style_button_glass(status)
        }
    }

    /// Warm amber selectable pill button (CurseForge active toggle / amber chips).
    pub fn style_button_amber_pill(
        &self,
        status: widget::button::Status,
        selected: bool,
    ) -> widget::button::Style {
        let a = self.accent_amber();
        if selected {
            widget::button::Style {
                background: Some(Background::Color(a.scale_alpha(0.20))),
                text_color: if self.is_light() {
                    a
                } else {
                    mix(a, iced::Color::WHITE)
                },
                border: Border {
                    color: a.scale_alpha(0.85),
                    width: 1.25,
                    radius: 10.0.into(),
                },
                shadow: iced::Shadow {
                    color: a.scale_alpha(0.20),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
            }
        } else {
            self.style_button_glass(status)
        }
    }

    /// Top navigation tab button (`Play`, `Edit`, `Logs`, `Files`, `Screenshot`, `Worlds`).
    pub fn style_button_tab(
        &self,
        status: widget::button::Status,
        active: bool,
        warn: bool,
    ) -> widget::button::Style {
        let p = if warn {
            self.accent_danger()
        } else {
            self.accent_primary()
        };
        let s = if warn {
            self.accent_amber()
        } else {
            self.accent_secondary()
        };
        if active {
            widget::button::Style {
                background: Some(self.gradient_raw(
                    Radians(f32::consts::FRAC_PI_2),
                    [(0.0, p.scale_alpha(0.20)), (1.0, s.scale_alpha(0.18))],
                )),
                text_color: self.get(Color::White),
                border: Border {
                    color: p.scale_alpha(0.70),
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: iced::Shadow {
                    color: p.scale_alpha(0.18),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
            }
        } else {
            match status {
                widget::button::Status::Hovered => widget::button::Style {
                    background: Some(Background::Color(self.get(Color::SecondDark).scale_alpha(0.55))),
                    text_color: self.get(Color::White),
                    border: Border {
                        color: p.scale_alpha(0.35),
                        width: 1.0,
                        radius: 9.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                },
                widget::button::Status::Pressed => widget::button::Style {
                    background: Some(Background::Color(p.scale_alpha(0.18))),
                    text_color: self.get(Color::White),
                    border: Border {
                        color: p.scale_alpha(0.55),
                        width: 1.0,
                        radius: 9.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                },
                _ => widget::button::Style {
                    background: Some(if warn {
                        Background::Color(self.accent_danger().scale_alpha(0.12))
                    } else {
                        Background::Color(iced::Color::TRANSPARENT)
                    }),
                    text_color: if warn {
                        self.accent_danger()
                    } else {
                        self.get(Color::SecondLight)
                    },
                    border: Border {
                        color: if warn {
                            self.accent_danger().scale_alpha(0.45)
                        } else {
                            iced::Color::TRANSPARENT
                        },
                        width: if warn { 1.0 } else { 0.0 },
                        radius: 9.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                },
            }
        }
    }

    /// Uniform dark glass tile for instance icon picker in Edit Instance.
    pub fn style_button_tile(
        &self,
        status: widget::button::Status,
        selected: bool,
    ) -> widget::button::Style {
        let p = self.accent_primary();
        let a = self.accent_amber();
        if selected {
            widget::button::Style {
                background: Some(self.gradient_raw(
                    Radians(0.4),
                    [(0.0, p.scale_alpha(0.22)), (1.0, self.get(Color::SecondDark).scale_alpha(0.85))],
                )),
                text_color: self.get(Color::White),
                border: Border {
                    color: mix(p, a),
                    width: 1.75,
                    radius: 12.0.into(),
                },
                shadow: iced::Shadow {
                    color: p.scale_alpha(0.28),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 10.0,
                },
            }
        } else {
            match status {
                widget::button::Status::Hovered => widget::button::Style {
                    background: Some(Background::Color(self.get(Color::SecondDark).scale_alpha(0.75))),
                    text_color: self.get(Color::White),
                    border: Border {
                        color: p.scale_alpha(0.55),
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                },
                _ => widget::button::Style {
                    background: Some(Background::Color(self.get(Color::ExtraDark).scale_alpha(0.68))),
                    text_color: self.get(Color::Light),
                    border: Border {
                        color: self.get(Color::SecondDark).scale_alpha(0.65),
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                },
            }
        }
    }

    pub fn style_button(
        &self,
        status: widget::button::Status,
        style: StyleButton,
    ) -> widget::button::Style {
        let p = self.accent_primary();
        match status {
            widget::button::Status::Active => {
                let color = match style {
                    StyleButton::Round | StyleButton::Flat => Color::SecondDark,
                    StyleButton::FlatDark
                    | StyleButton::RoundDark
                    | StyleButton::SemiDark(_)
                    | StyleButton::SemiDarkBorder(_) => Color::Dark,
                    StyleButton::FlatExtraDark
                    | StyleButton::SemiExtraDark(_)
                    | StyleButton::SemiWarnExtraDark(_) => Color::ExtraDark,
                };
                widget::button::Style {
                    background: Some(if let StyleButton::SemiWarnExtraDark(_) = style {
                        self.gradient_vertical([
                            (0.0, Color::ExtraDark),
                            (0.9, Color::ExtraDark),
                            (1.0, Color::SecondDark),
                        ])
                    } else if let StyleButton::Round = style {
                        self.gradient_vertical_raw([
                            (0.0, mix(self.get(Color::Dark), self.get(Color::SecondDark))),
                            (0.8, self.get(Color::SecondDark)),
                            (1.0, self.get(Color::SecondDark)),
                        ])
                    } else if let StyleButton::RoundDark = style {
                        self.gradient_vertical_raw([
                            (0.0, mix(self.get(Color::ExtraDark), self.get(Color::Dark))),
                            (0.8, self.get(Color::Dark)),
                            (1.0, self.get(Color::Dark)),
                        ])
                    } else if let StyleButton::Flat = style {
                        self.gradient_horizontal_raw([
                            (0.0, p),
                            (0.02, self.get(Color::SecondDark)),
                            (1.0, self.get(Color::Dark)),
                        ])
                    } else {
                        self.get_bg(color)
                    }),
                    text_color: self.get(Color::White),
                    border: if let StyleButton::Round = style {
                        Border {
                            radius: BORDER_RADIUS.into(),
                            width: BORDER_WIDTH,
                            color: mix(self.get(Color::SecondDark), p).scale_alpha(0.45),
                        }
                    } else if let StyleButton::SemiDarkBorder(n) = style {
                        Border {
                            radius: get_radius_semi(n),
                            width: BORDER_WIDTH,
                            color: self.get(Color::SecondDark),
                        }
                    } else {
                        self.get_border_style(&style, color)
                    },
                    ..Default::default()
                }
            }
            widget::button::Status::Hovered => {
                let color = match style {
                    StyleButton::Round
                    | StyleButton::SemiDark(_)
                    | StyleButton::SemiDarkBorder(_) => Color::Mid,
                    StyleButton::RoundDark | StyleButton::FlatDark => Color::SecondDark,
                    StyleButton::Flat
                    | StyleButton::FlatExtraDark
                    | StyleButton::SemiExtraDark(_)
                    | StyleButton::SemiWarnExtraDark(_) => Color::Dark,
                };
                widget::button::Style {
                    background: Some(if let StyleButton::SemiExtraDark(_) = style {
                        self.gradient_vertical([
                            (0.0, Color::Dark),
                            (0.9, Color::Dark),
                            (1.0, Color::ExtraDark),
                        ])
                    } else if let StyleButton::SemiWarnExtraDark(_) = style {
                        self.gradient_vertical([(0.0, Color::Dark), (1.0, Color::SecondDark)])
                    } else if let StyleButton::Round = style {
                        self.gradient_vertical_raw([
                            (0.0, mix(self.get(Color::SecondDark), p)),
                            (1.0, mix(self.get(Color::Dark), p)),
                        ])
                    } else if let StyleButton::RoundDark = style {
                        self.gradient_vertical_raw([
                            (0.0, mix(self.get(Color::Dark), self.get(Color::SecondDark))),
                            (1.0, self.get(Color::SecondDark)),
                        ])
                    } else if let StyleButton::FlatExtraDark = style {
                        self.gradient_horizontal_raw([
                            (0.0, self.get(Color::Dark)),
                            (0.5, mix(self.get(Color::Dark), self.get(Color::ExtraDark))),
                            (1.0, self.get(Color::Dark)),
                        ])
                    } else if let StyleButton::Flat = style {
                        self.gradient_horizontal_raw([
                            (0.0, p),
                            (0.02, mix(self.get(Color::SecondDark), p).scale_alpha(0.65)),
                            (1.0, self.get(Color::SecondDark)),
                        ])
                    } else {
                        self.get_bg(color)
                    }),
                    text_color: self.get(Color::White),
                    border: if let StyleButton::Round = style {
                        Border {
                            radius: BORDER_RADIUS.into(),
                            width: BORDER_WIDTH,
                            color: p.scale_alpha(0.85),
                        }
                    } else {
                        self.get_border_style(&style, color)
                    },
                    ..Default::default()
                }
            }
            widget::button::Status::Pressed => widget::button::Style {
                background: Some(Background::Color(mix(self.get(Color::SecondDark), p))),
                text_color: self.get(Color::White),
                border: self.get_border_style(&style, Color::Mid),
                ..Default::default()
            },
            widget::button::Status::Disabled => {
                let color = match style {
                    StyleButton::Flat
                    | StyleButton::Round
                    | StyleButton::RoundDark
                    | StyleButton::FlatDark => Color::Dark,
                    StyleButton::SemiDark(_) | StyleButton::SemiDarkBorder(_) => Color::ExtraDark,
                    // Selected button
                    StyleButton::SemiExtraDark(_)
                    | StyleButton::FlatExtraDark
                    | StyleButton::SemiWarnExtraDark(_) => Color::SecondDark,
                };
                widget::button::Style {
                    background: Some(if let StyleButton::SemiExtraDark(_) = style {
                        self.gradient_vertical([
                            (0.0, Color::SecondLight),
                            (0.1, Color::Dark),
                            (1.0, Color::ExtraDark),
                        ])
                    } else if let StyleButton::SemiWarnExtraDark(_) = style {
                        self.gradient_vertical([
                            (0.0, Color::Mid),
                            (0.1, Color::Dark),
                            (0.9, Color::Dark),
                            (1.0, Color::SecondDark),
                        ])
                    } else if let StyleButton::FlatExtraDark = style {
                        self.gradient_horizontal_raw([
                            (0.0, p),
                            (0.03, self.get(Color::SecondDark)),
                            (1.0, self.get(Color::Dark)),
                        ])
                    } else {
                        self.get_bg(color)
                    }),
                    text_color: self.get(Color::Light),
                    border: if let StyleButton::Round = style {
                        let (palette, color) = self.get_base(Color::SecondDark);
                        Border {
                            color: palette.get(color),
                            width: 0.5,
                            radius: BORDER_RADIUS.into(),
                        }
                    } else {
                        self.get_border_style(&style, color)
                    },
                    ..Default::default()
                }
            }
        }
    }

    fn gradient_vertical(&self, colors: impl IntoIterator<Item = (f32, Color)>) -> Background {
        self.gradient_vertical_raw(
            colors
                .into_iter()
                .map(|(offset, color)| (offset, self.get(color))),
        )
    }

    fn gradient_vertical_raw(
        &self,
        colors: impl IntoIterator<Item = (f32, iced::Color)>,
    ) -> Background {
        self.gradient_raw(Radians(0.0), colors)
    }

    fn gradient_horizontal_raw(
        &self,
        colors: impl IntoIterator<Item = (f32, iced::Color)>,
    ) -> Background {
        self.gradient_raw(Radians(f32::consts::FRAC_PI_2), colors)
    }

    pub fn gradient_raw(
        &self,
        angle: impl Into<Radians>,
        colors: impl IntoIterator<Item = (f32, iced::Color)>,
    ) -> Background {
        Background::Gradient(Gradient::Linear(
            Linear::new(angle).add_stops(
                colors
                    .into_iter()
                    .map(|(offset, color)| ColorStop { offset, color }),
            ),
        ))
    }

    pub fn style_radio(&self, status: widget::radio::Status, color: Color) -> widget::radio::Style {
        widget::radio::Style {
            background: self.get_bg(match status {
                widget::radio::Status::Active { .. } => Color::Dark,
                widget::radio::Status::Hovered { .. } => Color::SecondDark,
            }),
            dot_color: self.get(match status {
                widget::radio::Status::Active { .. } => Color::Light,
                widget::radio::Status::Hovered { .. } => Color::White,
            }),
            border_width: BORDER_WIDTH,
            border_color: self.get(Color::SecondLight),
            text_color: Some(self.get(color)),
        }
    }

    pub fn style_text(&self, color: Color) -> widget::text::Style {
        widget::text::Style {
            color: Some(self.get(color)),
        }
    }

    pub fn style_text_editor_box(
        &self,
        status: widget::text_editor::Status,
    ) -> widget::text_editor::Style {
        match status {
            widget::text_editor::Status::Active => widget::text_editor::Style {
                background: self.get_bg(Color::ExtraDark),
                border: self.get_border(Color::Dark),
                icon: self.get(Color::Light),
                placeholder: self.get(Color::Light),
                value: self.get(Color::White),
                selection: self.get(Color::Dark),
            },
            widget::text_editor::Status::Hovered => widget::text_editor::Style {
                background: self.get_bg(Color::ExtraDark),
                border: self.get_border(Color::SecondDark),
                icon: self.get(Color::Light),
                placeholder: self.get(Color::Light),
                value: self.get(Color::White),
                selection: self.get(Color::Dark),
            },
            widget::text_editor::Status::Focused => widget::text_editor::Style {
                background: self.get_bg(Color::ExtraDark),
                border: self.get_border(Color::Mid),
                icon: self.get(Color::Light),
                placeholder: self.get(Color::Light),
                value: self.get(Color::White),
                selection: self.get(Color::SecondDark),
            },
            widget::text_editor::Status::Disabled => widget::text_editor::Style {
                background: self.get_bg(Color::SecondDark),
                border: self.get_border(Color::SecondDark),
                icon: self.get(Color::Light),
                placeholder: self.get(Color::Light),
                value: self.get(Color::White),
                selection: self.get(Color::Dark),
            },
        }
    }

    pub fn style_text_editor_flat_extra_dark(
        &self,
        status: widget::text_editor::Status,
    ) -> widget::text_editor::Style {
        let border = Border {
            color: self.get(Color::ExtraDark),
            width: 0.0,
            radius: iced::border::Radius::new(0.0),
        };
        match status {
            widget::text_editor::Status::Active | widget::text_editor::Status::Hovered => {
                widget::text_editor::Style {
                    background: self.get_bg(Color::ExtraDark),
                    border,
                    icon: self.get(Color::Light),
                    placeholder: self.get(Color::Light),
                    value: self.get(Color::White),
                    selection: self.get(Color::Dark),
                }
            }
            widget::text_editor::Status::Focused => widget::text_editor::Style {
                background: self.get_bg(Color::ExtraDark),
                border,
                icon: self.get(Color::Light),
                placeholder: self.get(Color::Light),
                value: self.get(Color::White),
                selection: self.get(Color::SecondDark),
            },
            widget::text_editor::Status::Disabled => widget::text_editor::Style {
                background: self.get_bg(Color::ExtraDark),
                border,
                icon: self.get(Color::Light),
                placeholder: self.get(Color::Light),
                value: self.get(Color::SecondLight),
                selection: self.get(Color::Dark),
            },
        }
    }
}

fn get_radius_semi(radii: [bool; 4]) -> iced::border::Radius {
    let [tl, tr, bl, br] = radii;
    iced::border::Radius::new(0.0)
        .top_left(radius(tl))
        .top_right(radius(tr))
        .bottom_left(radius(bl))
        .bottom_right(radius(br))
}

fn radius(t: bool) -> f32 {
    if t { BORDER_RADIUS } else { 0.0 }
}

pub fn mix(color1: iced::Color, color2: iced::Color) -> iced::Color {
    // Calculate the average of each RGBA component
    let r = color1.r.midpoint(color2.r);
    let g = color1.g.midpoint(color2.g);
    let b = color1.b.midpoint(color2.b);
    let a = color1.a.midpoint(color2.a);

    // Return a new Color with the blended RGBA values
    iced::Color::from_rgba(r, g, b, a)
}
