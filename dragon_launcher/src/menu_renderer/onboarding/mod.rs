use std::sync::LazyLock;

use iced::widget::{self, column, image::Handle};

mod changelog;
mod welcome;

pub use changelog::changelog;

use crate::{
    menu_renderer::{tr, tsubtitle},
    state::Message,
    stylesheet::{
        color::Color,
        styles::{BORDER_RADIUS, BORDER_WIDTH, LauncherTheme},
    },
};

pub static IMG_LOGO: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_bytes(include_bytes!("../../../../assets/icon/dragon_logo.png").as_slice())
});

#[allow(dead_code)]
pub static IMG_MOD_STORE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_bytes(include_bytes!("../../../../assets/screenshots/mod_store.png").as_slice())
});

#[allow(dead_code)]
pub static IMG_MOD_DESCRIPTION: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_bytes(
        include_bytes!("../../../../assets/screenshots/mod_description.png").as_slice(),
    )
});

#[allow(dead_code)]
pub static IMG_MOD_MANAGE: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_bytes(include_bytes!("../../../../assets/screenshots/mod_manage.png").as_slice())
});

#[allow(dead_code)]
pub fn x86_warning() -> widget::Container<'static, Message, LauncherTheme> {
    x86_warning_lang("en")
}

pub fn x86_warning_lang(lang: &str) -> widget::Container<'static, Message, LauncherTheme> {
    widget::container(
        column![
            widget::text(tr(
                lang,
                "You downloaded the 32-bit version!\nYou may want the 64-bit version (x86_64)",
                "لقد نزّلت نسخة 32-بت!\nقد تريد نسخة 64-بت (x86_64)"
            ))
            .style(tsubtitle)
            .size(14)
            .shaping(widget::text::Shaping::Advanced),
            widget::button(
                widget::text(tr(lang, "Open Website", "فتح الموقع"))
                    .shaping(widget::text::Shaping::Advanced)
            )
            .padding([6, 12])
            .on_press(Message::CoreOpenLink(ql_core::WEBSITE.to_owned()))
        ]
        .align_x(iced::Alignment::Center)
        .padding(12)
        .spacing(8),
    )
    .style(|t: &LauncherTheme| {
        t.style_container_round_box(BORDER_WIDTH, Color::Dark, BORDER_RADIUS)
    })
}
