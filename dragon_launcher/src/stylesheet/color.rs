pub struct Palette {
    extra_dark: [u8; 3],
    dark: [u8; 3],
    second_dark: [u8; 3],
    mid: [u8; 3],
    second_light: [u8; 3],
    light: [u8; 3],
    white: [u8; 3],
}

// DragonLauncher default identity ("Dragon Ember"): warm charcoal + ember orange.
pub const DRAGON_EMBER_DARK: Palette = Palette {
    extra_dark: [0x16, 0x0d, 0x0a],
    dark: [0x26, 0x16, 0x11],
    second_dark: [0x6b, 0x2a, 0x13],
    mid: [0xf9, 0x73, 0x16],
    second_light: [0xfd, 0xba, 0x74],
    light: [0xff, 0xed, 0xd5],
    white: [0xff, 0xf7, 0xed],
};

pub const DRAGON_EMBER_LIGHT: Palette = Palette {
    extra_dark: [0x16, 0x0d, 0x0a],
    dark: [0x36, 0x1e, 0x12],
    second_dark: [0x9a, 0x4a, 0x1f],
    mid: [0xea, 0x58, 0x0c],
    second_light: [0xfd, 0xc4, 0x8a],
    light: [0xff, 0xe8, 0xd6],
    white: [0xff, 0xf7, 0xed],
};

// Second DragonLauncher theme ("Jade Dragon"): deep jade green + gold accent.
pub const JADE_DRAGON: Palette = Palette {
    extra_dark: [0x0a, 0x1c, 0x16],
    dark: [0x12, 0x2e, 0x24],
    second_dark: [0x1d, 0x5c, 0x46],
    mid: [0xd9, 0xa4, 0x41],
    second_light: [0xa7, 0xd7, 0xb5],
    light: [0xe7, 0xf5, 0xec],
    white: [0xf4, 0xfb, 0xf7],
};

// "Obsidian Cyan": near-black navy + electric cyan accent.
pub const OBSIDIAN_CYAN: Palette = Palette {
    extra_dark: [0x05, 0x0b, 0x12],
    dark: [0x0a, 0x16, 0x22],
    second_dark: [0x12, 0x32, 0x4a],
    mid: [0x22, 0xd3, 0xee],
    second_light: [0x67, 0xe8, 0xf9],
    light: [0xdb, 0xea, 0xfe],
    white: [0xf0, 0xf9, 0xff],
};

// "Void Violet": deep indigo void + violet accent.
pub const VOID_VIOLET: Palette = Palette {
    extra_dark: [0x0d, 0x07, 0x16],
    dark: [0x1b, 0x10, 0x30],
    second_dark: [0x35, 0x21, 0x5e],
    mid: [0xa7, 0x8b, 0xfa],
    second_light: [0xc4, 0xb5, 0xfd],
    light: [0xed, 0xe9, 0xfe],
    white: [0xf5, 0xf3, 0xff],
};

// "Blood Moon": blackened wine + rose/crimson accent.
pub const BLOOD_MOON: Palette = Palette {
    extra_dark: [0x16, 0x07, 0x08],
    dark: [0x2b, 0x0f, 0x12],
    second_dark: [0x5b, 0x1a, 0x22],
    mid: [0xf4, 0x3f, 0x5e],
    second_light: [0xfd, 0xa4, 0xaf],
    light: [0xff, 0xe4, 0xe6],
    white: [0xff, 0xf7, 0xf7],
};

pub const BROWN: Palette = Palette {
    extra_dark: [0x00, 0x00, 0x00],
    dark: [0x3d, 0x21, 0x1a],
    second_dark: [0x6f, 0x4d, 0x38],
    mid: [0xa0, 0x78, 0x56],
    second_light: [0xcb, 0xb7, 0x99],
    light: [0xf0, 0xf0, 0xcf],
    white: [0xff, 0xff, 0xff],
};

pub const SKY_BLUE: Palette = Palette {
    extra_dark: [0x1a, 0x1b, 0x26],
    dark: [0x1a, 0x2f, 0x41],
    second_dark: [0x0f, 0x51, 0x73],
    mid: [0x48, 0x85, 0xa4],
    second_light: [0xa3, 0xd3, 0xfa],
    light: [0xe6, 0xf2, 0xff],
    white: [0xf5, 0xf9, 0xfe],
};

pub const CATPPUCCIN: Palette = Palette {
    extra_dark: [0x11, 0x11, 0x1b],
    dark: [0x1e, 0x1e, 0x2e],
    second_dark: [0x57, 0x56, 0x67],
    mid: [0x76, 0x75, 0x88],
    second_light: [0xf2, 0xcd, 0xcd],
    light: [0xfc, 0xe0, 0xda],
    white: [0xf7, 0xea, 0xe6],
};

pub const TEAL: Palette = Palette {
    extra_dark: [0x1b, 0x30, 0x30],
    dark: [0x26, 0x43, 0x44],
    second_dark: [0x30, 0x56, 0x57],
    mid: [0x6e, 0xa0, 0x7f],
    second_light: [0xa4, 0xc0, 0x7e],
    light: [0xfa, 0xff, 0x95],
    white: [0xfc, 0xff, 0xc8],
};

pub const HALLOWEEN: Palette = Palette {
    extra_dark: [0x1a, 0x0a, 0x0a],
    dark: [0x2d, 0x14, 0x14],
    second_dark: [0x4a, 0x20, 0x20],
    mid: [0xd9, 0x45, 0x00],
    second_light: [0xff, 0xb0, 0x60],
    light: [0xff, 0xdd, 0xaa],
    white: [0xff, 0xf2, 0xd9],
};

pub const ADWAITA_DARK: Palette = Palette {
    extra_dark: [0x22, 0x22, 0x26],
    dark: [0x2e; 3],
    second_dark: [0x45, 0x45, 0x48],
    mid: [0x58, 0x58, 0x5d],
    second_light: [0x91, 0x91, 0x92],
    // maybe make these 2 *slightly* distinct?
    light: [0xff, 0xff, 0xff],
    white: [0xff, 0xff, 0xff],
};

pub const ADWAITA_LIGHT: Palette = Palette {
    extra_dark: [0xfa, 0xfa, 0xfb],
    dark: [0xeb, 0xeb, 0xed],
    second_dark: [0xd8, 0xd8, 0xdb],
    mid: [0x91, 0x91, 0x92],
    second_light: [0x40, 0x40, 0x44],
    light: [0, 0, 6],
    white: [0; 3],
};

#[derive(Clone, Copy)]
pub enum Color {
    ExtraDark,
    Dark,
    SecondDark,
    Light,
    SecondLight,
    Mid,
    White,
}

impl Color {
    pub fn invert(self) -> Color {
        match self {
            Color::ExtraDark => Color::Light,
            Color::Dark => Color::White,
            Color::SecondDark => Color::SecondLight,
            Color::Mid => Color::Mid,
            Color::SecondLight => Color::SecondDark,
            Color::Light => Color::Dark,
            Color::White => Color::ExtraDark,
        }
    }
}

pub trait IntoIced {
    fn into_color(self) -> iced::Color;
}
impl IntoIced for [u8; 3] {
    fn into_color(self) -> iced::Color {
        iced::Color::from_rgb8(self[0], self[1], self[2])
    }
}

impl Palette {
    pub fn get(&self, color: Color) -> iced::Color {
        match color {
            Color::Dark => self.dark.into_color(),
            Color::SecondDark => self.second_dark.into_color(),
            Color::Light => self.light.into_color(),
            Color::SecondLight => self.second_light.into_color(),
            Color::Mid => self.mid.into_color(),
            Color::White => self.white.into_color(),
            Color::ExtraDark => self.extra_dark.into_color(),
        }
    }
}
