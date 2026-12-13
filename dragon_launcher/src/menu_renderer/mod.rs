use iced::{
    Alignment, Length,
    widget::{self, column, row, tooltip::Position},
};
use ql_auth::AccountType;
use ql_core::Progress;

use crate::{
    config::LauncherConfig,
    icons,
    state::{
        AccountMessage, InfoMessageKind, InstallModsMessage, LauncherSettingsMessage,
        LauncherSettingsTab, LicenseTab, ManageModsMessage, MenuCurseforgeManualDownload,
        MenuLicense, Message, ProgressBar,
    },
    stylesheet::{color::Color, styles::LauncherTheme, widgets::StyleButton},
};
use crate::{
    state::InfoMessage,
    stylesheet::styles::LauncherThemeLightness,
};

mod create;
mod duplicate;
mod edit_instance;
mod launch;
mod log;
mod login;
mod mods;
mod onboarding;
mod settings;
mod shortcuts;
mod sidebar;

pub(crate) use launch::{
    INSTANCE_ICON_CHOICES, edition_icon_id, files_navigate, instance_icon_handle,
    instance_icon_id, instance_skin_path, invalidate_screenshots_cache, set_instance_icon,
};
pub use onboarding::{IMG_LOGO, changelog};

/// Pick the localized string for the active UI language ("ar" = Arabic).
pub fn tr<'a>(lang: &str, en: &'a str, ar: &'a str) -> &'a str {
    if lang == "ar" { ar } else { en }
}

/// Grammatically accurate Arabic counter formatting (0, 1, 2, 3..=10, 11+).
pub fn ar_count(n: usize, zero: &str, one: &str, two: &str, few: &str, many: &str) -> String {
    match n {
        0 => zero.to_owned(),
        1 => one.to_owned(),
        2 => two.to_owned(),
        3..=10 => format!("{n} {few}"),
        _ => format!("{n} {many}"),
    }
}

/// Bounded LRU cache for local filesystem images (skins, world icons, screenshots)
/// so `view()` never calls `Handle::from_path`, which allocates a fresh `Id::unique()`
/// and forces a full-res disk read + PNG decode + GPU texture upload on every frame.
pub fn cached_local_image(path: &std::path::Path, max_edge: u32) -> Option<widget::image::Handle> {
    use std::{
        collections::HashMap,
        path::PathBuf,
        sync::{LazyLock, Mutex},
        time::{Instant, SystemTime},
    };

    const MAX_ENTRIES: usize = 72;

    struct CachedLocalImg {
        mtime: Option<SystemTime>,
        max_edge: u32,
        handle: widget::image::Handle,
        last_used: Instant,
    }

    static LOCAL_IMAGE_CACHE: LazyLock<Mutex<HashMap<PathBuf, CachedLocalImg>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));

    let mtime = std::fs::metadata(path).ok().and_then(|m| m.modified().ok());
    if mtime.is_none() && !path.exists() {
        return None;
    }

    let now = Instant::now();
    {
        let mut guard = LOCAL_IMAGE_CACHE
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = guard.get_mut(path)
            && entry.mtime == mtime
            && entry.max_edge == max_edge
        {
            entry.last_used = now;
            return Some(entry.handle.clone());
        }
    }

    let bytes = ql_mod_manager::store::image::load_local_thumbnail(path, max_edge)?;
    let handle = widget::image::Handle::from_bytes(bytes);

    let mut guard = LOCAL_IMAGE_CACHE
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    if guard.len() >= MAX_ENTRIES {
        let mut ages: Vec<(Instant, PathBuf)> = guard
            .iter()
            .map(|(k, v)| (v.last_used, k.clone()))
            .collect();
        ages.sort_unstable_by_key(|(ts, _)| *ts);
        for (_, k) in ages.into_iter().take(16) {
            guard.remove(&k);
        }
    }
    guard.insert(
        path.to_path_buf(),
        CachedLocalImg {
            mtime,
            max_edge,
            handle: handle.clone(),
            last_used: now,
        },
    );
    Some(handle)
}

pub const GITHUB: &str = "https://github.com/Ahmaddragon11/DragonLauncher";

pub const FONT_MONO: iced::Font = iced::Font::with_name("JetBrains Mono");
pub const FONT_DEFAULT: iced::Font = iced::Font::with_name("Inter");

pub type Element<'a> = iced::Element<'a, Message, LauncherTheme>;
pub type Column<'a> = widget::Column<'a, Message, LauncherTheme>;

const PADDING_NOT_BOTTOM: iced::Padding = iced::Padding {
    top: 10.0,
    bottom: 0.0,
    left: 10.0,
    right: 10.0,
};

const CTXI_SIZE: u16 = 10;

fn ctx_button_icon<'a>(
    icon: widget::Text<'a, LauncherTheme>,
    e: &'a str,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(
        row![
            icon,
            widget::text(e)
                .size(13)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .spacing(10),
    )
    .width(Length::Fill)
    .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatDark))
    .padding(2)
}

fn ctx_button_empty(e: &str) -> widget::Button<'_, Message, LauncherTheme> {
    let icon = icons::cross_s(CTXI_SIZE).style(|_| widget::text::Style {
        color: Some(iced::Color::TRANSPARENT),
    });

    widget::button(
        row![
            icon,
            widget::text(e)
                .size(13)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .spacing(10),
    )
    .width(Length::Fill)
    .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatDark))
    .padding(2)
}

fn ctx_button(e: &str) -> widget::Button<'_, Message, LauncherTheme> {
    widget::button(
        widget::text(e)
            .size(13)
            .shaping(widget::text::Shaping::Advanced),
    )
    .width(Length::Fill)
    .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatDark))
    .padding(2)
}

fn view_info_message_lang<'a>(
    message: &'a InfoMessage,
    close: Message,
    lang: &'a str,
) -> widget::Container<'a, Message, LauncherTheme> {
    let is_error = matches!(message.kind, InfoMessageKind::Error);
    let icon = if is_error {
        icons::qm()
    } else {
        icons::checkmark()
    };

    widget::container(
        row![
            icon.style(move |t: &LauncherTheme| widget::text::Style {
                color: Some(if is_error {
                    t.accent_danger()
                } else {
                    t.accent_primary()
                }),
            })
            .size(13),
            widget::text(&message.text)
                .size(13)
                .style(|t: &LauncherTheme| t.style_text(Color::Light))
                .shaping(widget::text::Shaping::Advanced),
            widget::horizontal_space(),
        ]
        .push_maybe(if let InfoMessageKind::AtPath(path) = &message.kind {
            Some(
                button_with_icon(icons::folder_s(11), tr(lang, "Open", "فتح"), 12)
                    .padding([4, 10])
                    .style(LauncherTheme::style_button_glass)
                    .on_press_with(|| Message::CoreOpenPath(path.clone())),
            )
        } else {
            None
        })
        .push(
            widget::button(
                icons::close()
                    .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                    .size(12),
            )
            .padding([3, 6])
            .style(LauncherTheme::style_button_glass)
            .on_press(close),
        )
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([8, 14])
    .style(move |t: &LauncherTheme| {
        let accent = if is_error {
            t.accent_danger()
        } else {
            t.accent_primary()
        };
        widget::container::Style {
            text_color: Some(t.get(Color::Light)),
            background: Some(iced::Background::Color(accent.scale_alpha(0.12))),
            border: iced::Border {
                color: accent.scale_alpha(0.45),
                width: 1.0,
                radius: 0.0.into(),
            },
            shadow: iced::Shadow::default(),
        }
    })
}

pub fn checkered_list<'a, Item: Into<Element<'a>>>(
    children: impl IntoIterator<Item = Item>,
) -> Column<'a> {
    widget::column(children.into_iter().map(|e| {
        widget::container(e)
            .width(Length::Fill)
            .padding(18)
            .style(LauncherTheme::style_card)
            .into()
    }))
    .spacing(12)
    .padding(14)
}

#[allow(dead_code)]
pub fn select_box<'a>(
    e: impl Into<Element<'a>>,
    is_checked: bool,
    message: Message,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(e)
        .padding([6, 12])
        .on_press(message)
        .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_checked))
}

pub fn link<'a>(
    e: impl Into<Element<'a>>,
    url: String,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(underline(e, Color::Mid))
        .on_press(Message::CoreOpenLink(url))
        .padding(0)
        .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::FlatDark))
}

pub fn underline<'a>(
    e: impl Into<Element<'a>>,
    color: Color,
) -> widget::Stack<'a, Message, LauncherTheme> {
    widget::stack!(
        column![e.into()],
        column![
            widget::vertical_space(),
            widget::horizontal_rule(1).style(move |t: &LauncherTheme| t.style_rule(color, 1)),
            widget::Space::with_height(1),
        ]
    )
}

pub fn center_x<'a>(e: impl Into<Element<'a>>) -> widget::Row<'a, Message, LauncherTheme> {
    row![
        widget::horizontal_space(),
        e.into(),
        widget::horizontal_space(),
    ]
}

pub fn tooltip<'a>(
    e: impl Into<Element<'a>>,
    tooltip: impl Into<Element<'a>>,
    position: Position,
) -> widget::Tooltip<'a, Message, LauncherTheme> {
    widget::tooltip(e, tooltip, position)
        .padding(8)
        .style(|n: &LauncherTheme| widget::container::Style {
            text_color: Some(n.get(Color::White)),
            background: Some(n.get_bg(Color::ExtraDark)),
            border: iced::Border {
                color: n.accent_primary().scale_alpha(0.45),
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: iced::Shadow {
                color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.45),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 10.0,
            },
        })
}

pub fn tooltip_text<'a>(
    e: impl Into<Element<'a>>,
    label: &'a str,
    position: Position,
) -> widget::Tooltip<'a, Message, LauncherTheme> {
    tooltip(
        e,
        widget::text(label)
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
        position,
    )
}

pub fn back_button_lang<'a>(lang: &str) -> widget::Button<'a, Message, LauncherTheme> {
    button_with_icon(icons::back_s(13), tr(lang, "Back", "رجوع"), 14)
        .style(LauncherTheme::style_button_glass)
}

pub fn ctxbox<'a>(inner: impl Into<Element<'a>>) -> widget::Container<'a, Message, LauncherTheme> {
    widget::container(widget::mouse_area(inner).on_press(Message::Nothing))
        .padding(10)
        .style(LauncherTheme::style_card_accent)
}

pub fn offsetbox<'a>(
    base: impl Into<Element<'a>>,
    inner: impl Into<Element<'a>>,
    x: impl Into<Length>,
    y: impl Into<Length>,
    width: u16,
) -> widget::Stack<'a, Message, LauncherTheme> {
    widget::stack!(base.into(), offset(ctxbox(inner).width(width), x, y))
}

pub fn subbutton_with_icon<'a>(
    icon: impl Into<Element<'a>>,
    text: &'a str,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(
        row![icon.into()]
            .push_maybe(
                (!text.is_empty()).then_some(
                    widget::text(text)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                ),
            )
            .align_y(Alignment::Center)
            .spacing(8)
            .padding(1),
    )
    .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
}

pub fn button_with_icon<'a>(
    icon: impl Into<Element<'a>>,
    text: &'a str,
    size: u16,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(
        row![icon.into()]
            .push_maybe(
                (!text.is_empty()).then_some(
                    widget::text(text)
                        .size(size)
                        .shaping(widget::text::Shaping::Advanced),
                ),
            )
            .align_y(Alignment::Center)
            .spacing(f32::from(size) / 1.6),
    )
    .padding([6, 12])
}

#[allow(unreachable_code)]
pub fn shortcut_ctrl<'a>(key: &str) -> Element<'a> {
    #[cfg(target_os = "macos")]
    return widget::text!("Command + {key}")
        .size(12)
        .shaping(widget::text::Shaping::Advanced)
        .into();

    widget::text!("Control + {key}")
        .size(12)
        .shaping(widget::text::Shaping::Advanced)
        .into()
}

fn sidebar_button<'a, A: PartialEq>(
    current: &A,
    selected: &A,
    text: impl Into<Element<'a>>,
    message: Message,
) -> widget::Button<'a, Message, LauncherTheme> {
    let is_selected = current == selected;
    widget::button(text)
        .on_press_maybe((!is_selected).then_some(message))
        .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::FlatExtraDark))
        .width(Length::Fill)
}

fn tsubtitle(t: &LauncherTheme) -> widget::text::Style {
    t.style_text(Color::SecondLight)
}

fn barthin(t: &LauncherTheme) -> widget::rule::Style {
    t.style_rule(Color::SecondDark, 1)
}

fn sidebar<'a>(
    id: &'static str,
    header: Option<Element<'a>>,
    children: impl IntoIterator<Item = Element<'a>>,
) -> widget::Container<'a, Message, LauncherTheme> {
    widget::container(
        column![
            widget::Column::new()
                .push_maybe(header)
                .padding(PADDING_NOT_BOTTOM),
            widget::scrollable(widget::column(children))
                .style(LauncherTheme::style_scrollable_flat_extra_dark)
                .height(Length::Fill)
                .id(widget::scrollable::Id::new(id))
        ]
        .spacing(10),
    )
    .width(190)
    .style(|n: &LauncherTheme| n.style_container_sharp_box(0.0, Color::ExtraDark))
}

fn offset<'a>(
    e: impl Into<Element<'a>>,
    x: impl Into<Length>,
    y: impl Into<Length>,
) -> widget::Row<'a, Message, LauncherTheme> {
    row![
        widget::Space::with_width(x),
        column![widget::Space::with_height(y), e.into()]
    ]
}

fn dots(tick_timer: usize) -> String {
    ".".repeat((tick_timer % 3) + 1)
}

#[cfg(feature = "auto_update")]
impl crate::state::MenuLauncherUpdate {
    pub fn view(&'_ self, lang: &str) -> Element<'_> {
        if let Some(progress) = &self.progress {
            return column![
                widget::text(tr(
                    lang,
                    "Updating DragonLauncher...",
                    "جارٍ تحديث DragonLauncher..."
                ))
                .shaping(widget::text::Shaping::Advanced),
                progress.view()
            ]
            .padding(10)
            .into();
        }
        column![
            widget::text(tr(
                lang,
                "A new launcher update has been found! Do you want to download it?",
                "يتوفّر تحديث جديد للّانشر! هل تريد تنزيله؟"
            ))
            .shaping(widget::text::Shaping::Advanced),
            widget::Row::new()
            .push_maybe((!cfg!(target_os = "macos")).then_some(
                button_with_icon(icons::download(), tr(lang, "Download", "تنزيل"), 16)
                    .on_press(Message::UpdateDownloadStart))
            )
            .push(back_button_lang(lang).on_press(back_to_launch_screen(None)))
            .push(button_with_icon(icons::globe(), tr(lang, "Open Website", "فتح الموقع"), 16)
                .on_press(Message::CoreOpenLink(ql_core::WEBSITE.to_owned())))
            .spacing(5).wrap(),
        ]
        // WARN: Auto update configurations
        .push_maybe(cfg!(target_os = "linux").then_some(
            column![
                widget::text(tr(
                    lang,
                    "If you installed this launcher from a package manager/store (flatpak/apt/dnf/pacman/..) then update from there",
                    "إذا ثبّتّ هذا اللانشر من مدير حزم أو متجر (flatpak/apt/dnf/pacman/..) فحدّثه من هناك"
                ))
                .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "If you downloaded it from website then it's fine.",
                    "إذا نزّلته مباشرةً من الموقع فيمكنك التحديث من هنا."
                ))
                .shaping(widget::text::Shaping::Advanced),
            ]
        ))
        .padding(10)
        .spacing(10)
        .into()
    }
}

pub fn get_mode_selector(config: &LauncherConfig) -> Element<'static> {
    const PADDING: iced::Padding = iced::Padding {
        top: 5.0,
        bottom: 5.0,
        right: 10.0,
        left: 10.0,
    };

    let td = |t: &LauncherTheme| t.style_text(Color::Mid);

    let theme = config.ui_mode.unwrap_or_default();
    let lang = config.c_language();
    widget::row(LauncherThemeLightness::ALL.iter().map(|n| {
        let name = widget::text(match n {
            LauncherThemeLightness::Light => tr(lang, "Light", "فاتح"),
            LauncherThemeLightness::Dark => tr(lang, "Dark", "داكن"),
            LauncherThemeLightness::Auto => tr(lang, "Auto", "تلقائي"),
        })
        .size(14)
        .shaping(widget::text::Shaping::Advanced);
        let icon = match n {
            LauncherThemeLightness::Light => icons::mode_light_s(14),
            LauncherThemeLightness::Dark => icons::mode_dark_s(14),
            LauncherThemeLightness::Auto => icons::refresh_s(14),
        };

        if *n == theme {
            widget::container(row![icon.style(td), name].spacing(5))
                .padding(PADDING)
                .into()
        } else {
            widget::button(row![icon, name].spacing(5))
                .on_press(LauncherSettingsMessage::ThemePicked(*n).into())
                .into()
        }
    }))
    .spacing(5)
    .wrap()
    .into()
}

pub fn back_to_launch_screen(message: Option<InfoMessage>) -> Message {
    Message::MScreenOpen {
        message,
        clear_selection: false,
    }
}

impl<T: Progress> ProgressBar<T> {
    /// Fraction in `0.0..=1.0` (guards against `total == 0` and overshoot).
    pub fn fraction(&self) -> f32 {
        let total = T::total();
        if total <= f32::EPSILON {
            return 0.0;
        }
        (self.num / total).clamp(0.0, 1.0)
    }

    pub fn view(&'_ self) -> Column<'_> {
        let total = T::total();
        let percent = (self.fraction() * 100.0).round() as u32;
        column![
            row![
                widget::text(self.message.as_deref().unwrap_or(""))
                    .size(13)
                    .style(|t: &LauncherTheme| t.style_text(Color::Light))
                    .shaping(widget::text::Shaping::Advanced)
                    .width(Length::Fill),
                widget::text(format!("{percent}%"))
                    .size(13)
                    .font(FONT_MONO)
                    .style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_primary()),
                    }),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            widget::progress_bar(0.0..=total, self.num.clamp(0.0, total)).height(10),
        ]
        .spacing(8)
    }
}

/// A centered glass card used by every long-running download / install
/// screen (Forge, NeoForge, Fabric, Java, modpacks, mod updates...).
///
/// It is drawn on an opaque surface so it stays readable even when the
/// window opacity setting is lowered.
pub fn progress_card<'a>(
    title: String,
    subtitle: &'a str,
    sections: Vec<(String, Element<'a>)>,
    tick_timer: usize,
    footer: Option<Element<'a>>,
) -> Element<'a> {
    let phase = LauncherTheme::pulse_wave(tick_timer);
    let dots = LauncherTheme::anim_wave_dots(tick_timer);

    let header = row![
        widget::container(icons::download_s(20).style(|t: &LauncherTheme| {
            widget::text::Style {
                color: Some(t.accent_primary()),
            }
        }))
        .width(46)
        .height(46)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |t: &LauncherTheme| t.style_card_pulse(phase)),
        column![
            widget::text(title)
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::text(subtitle)
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(3)
        .width(Length::Fill),
        widget::text(dots)
            .size(13)
            .font(FONT_MONO)
            .style(|t: &LauncherTheme| widget::text::Style {
                color: Some(t.accent_primary()),
            }),
    ]
    .spacing(14)
    .align_y(Alignment::Center);

    let mut body = column![header].spacing(16);
    for (label, section) in sections {
        body = body.push(
            column![]
                .push_maybe((!label.is_empty()).then(|| {
                    widget::text(label)
                        .size(13)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced)
                }))
                .push(section)
                .spacing(8),
        );
    }
    let body = body.push_maybe(footer);

    widget::container(
        widget::container(body)
            .padding(24)
            .max_width(620)
            .style(|t: &LauncherTheme| {
                let mut s = t.style_card_accent();
                s.background = Some(iced::Background::Color(t.get(Color::Dark)));
                s
            }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(24)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(|t: &LauncherTheme| widget::container::Style {
        background: Some(iced::Background::Color(t.get(Color::ExtraDark))),
        ..Default::default()
    })
    .into()
}

impl MenuCurseforgeManualDownload {
    pub fn view(&'_ self, lang: &str) -> Element<'_> {
        column![
            widget::text(tr(
                lang,
                "Some Curseforge mods have blocked this launcher!\nYou need to manually download the files and add them to your mods",
                "بعض مودات CurseForge تمنع التنزيل التلقائي في هذا اللانشر!\nتحتاج إلى تنزيل الملفات يدويًا ثم إضافتها إلى المودات."
            ))
            .shaping(widget::text::Shaping::Advanced),

            widget::scrollable(
                widget::column(self.not_allowed.iter().map(|entry| {
                    row![
                        widget::button(
                            widget::text(tr(lang, "Open link", "فتح الرابط"))
                                .size(14)
                                .shaping(widget::text::Shaping::Advanced)
                        )
                        .on_press_with(|| Message::CoreOpenLink(format!(
                            "https://www.curseforge.com/minecraft/{}/{}/download/{}",
                            entry.project_type.to_curseforge_str(),
                            entry.slug,
                            entry.file_id
                        ))),
                        widget::text(&*entry.name)
                            .shaping(widget::text::Shaping::Advanced)
                    ]
                    .align_y(Alignment::Center)
                    .spacing(10)
                    .into()
                }))
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(LauncherTheme::style_scrollable_flat_extra_dark),

            widget::text(tr(
                lang,
                "Warning: Ignoring this may lead to crashes!",
                "تحذير: تجاهل هذه الخطوة قد يؤدي إلى تعطّل اللعبة!"
            ))
            .shaping(widget::text::Shaping::Advanced),
            row![
                widget::button(
                    widget::text(tr(
                        lang,
                        "+ Select above downloaded files",
                        "+ اختر الملفات المنزّلة أعلاه"
                    ))
                    .size(14)
                    .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(ManageModsMessage::AddFile(self.delete_mods, ql_mod_manager::store::QueryType::ModPacks).into()),
                widget::button(
                    widget::text(tr(lang, "Continue", "متابعة"))
                        .size(14)
                        .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(InstallModsMessage::Open.into()),
                widget::checkbox(tr(lang, "Delete files when done", "حذف الملفات عند الانتهاء"), self.delete_mods)
                    .text_size(14)
                    .text_shaping(widget::text::Shaping::Advanced)
                    .on_toggle(|t| ManageModsMessage::CurseforgeManualToggleDelete(t).into())
            ].spacing(5).align_y(Alignment::Center).wrap()
        ]
        .padding(10)
        .spacing(10)
        .into()
    }
}

impl MenuLicense {
    pub fn view(&'_ self, lang: &str) -> Element<'_> {
        let side = sidebar(
            "MenuLicense:sidebar",
            Some(
                back_button_lang(lang)
                    .on_press(LauncherSettingsMessage::Open(LauncherSettingsTab::About).into())
                    .into(),
            ),
            LicenseTab::ALL.iter().map(|tab| {
                let text = widget::text(match tab {
                    LicenseTab::Gpl3 => tr(lang, "DragonLauncher", "DragonLauncher"),
                    LicenseTab::OpenFontLicense => tr(
                        lang,
                        "Fonts (Inter/Jetbrains Mono)",
                        "الخطوط (Inter/Jetbrains Mono)",
                    ),
                    LicenseTab::PasswordAsterisks => {
                        tr(lang, "Password Asterisks Font", "خط Password Asterisks")
                    }
                    LicenseTab::ForgeInstallerApache => {
                        tr(lang, "Forge Installer", "مثبّت Forge")
                    }
                    LicenseTab::Lwjgl => tr(lang, "LWJGL", "LWJGL"),
                })
                .shaping(widget::text::Shaping::Advanced);
                sidebar_button(
                    tab,
                    &self.selected_tab,
                    text,
                    Message::LicenseChangeTab(*tab),
                )
                .into()
            }),
        );
        let editor = widget::scrollable(
            widget::text_editor(&self.content)
                .on_action(Message::LicenseAction)
                .style(LauncherTheme::style_text_editor_flat_extra_dark),
        )
        .style(LauncherTheme::style_scrollable_flat_dark);

        if lang == "ar" {
            row![editor, side].into()
        } else {
            row![side, editor].into()
        }
    }
}

pub fn view_account_login<'a>(lang: &str) -> Element<'a> {
    column![
        back_button_lang(lang).on_press(back_to_launch_screen(None)),
        widget::vertical_space(),
        row![
            widget::horizontal_space(),
            column![
                widget::text(tr(lang, "Login", "تسجيل الدخول"))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                widget::button(
                    widget::text(tr(
                        lang,
                        "Login with Microsoft",
                        "تسجيل الدخول عبر Microsoft"
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(Message::Account(AccountMessage::OpenMenu {
                    is_from_welcome_screen: false,
                    kind: AccountType::Microsoft
                })),
                widget::button(
                    widget::text(tr(lang, "Login with ely.by", "تسجيل الدخول عبر ely.by"))
                        .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(Message::Account(AccountMessage::OpenMenu {
                    is_from_welcome_screen: false,
                    kind: AccountType::ElyBy
                })),
                widget::button(
                    widget::text(tr(
                        lang,
                        "Login with littleskin",
                        "تسجيل الدخول عبر littleskin"
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(Message::Account(AccountMessage::OpenMenu {
                    is_from_welcome_screen: false,
                    kind: AccountType::LittleSkin
                })),
            ]
            .align_x(Alignment::Center)
            .spacing(5),
            widget::horizontal_space(),
        ],
        widget::vertical_space(),
    ]
    .padding(10)
    .spacing(5)
    .into()
}

pub fn view_error<'a>(error: &'a str, lang: &'a str) -> Element<'a> {
    // `error` itself is a dynamic message from elsewhere; only the prefix is localized here.
    let error_text = if lang == "ar" {
        format!("خطأ: {error}")
    } else {
        format!("Error: {error}")
    };
    widget::scrollable(
        column![
            widget::text(error_text).shaping(widget::text::Shaping::Advanced),
            row![
                widget::button(
                    widget::text(tr(lang, "Back", "رجوع")).shaping(widget::text::Shaping::Advanced)
                )
                .on_press(back_to_launch_screen(None)),
                widget::button(
                    widget::text(tr(lang, "Copy Error", "نسخ الخطأ"))
                        .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(Message::CoreCopyError),
                widget::button(
                    widget::text(tr(lang, "Copy Error + Log", "نسخ الخطأ + السجل"))
                        .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(Message::CoreCopyLog),
            ]
            .spacing(5)
            .wrap()
        ]
        .padding(10)
        .spacing(10),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(LauncherTheme::style_scrollable_flat_extra_dark)
    .into()
}

pub fn view_log_upload_result<'a>(url: &'a str, lang: &'a str) -> Element<'a> {
    column![
        back_button_lang(lang).on_press(back_to_launch_screen(None)),
        column![
            widget::vertical_space(),
            widget::text(tr(lang, "Log uploaded successfully!", "تم رفع السجل بنجاح!"))
                .size(20)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "Your log has been uploaded to mclo.gs. You can share the link below:",
                "تم رفع سجلك إلى mclo.gs. يمكنك مشاركة الرابط أدناه:"
            ))
            .size(14)
            .shaping(widget::text::Shaping::Advanced),
            widget::container(
                row![
                    widget::text(url).font(FONT_MONO),
                    widget::button(
                        widget::text(tr(lang, "Copy", "نسخ"))
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .on_press(Message::CoreCopyText(url.to_string())),
                    widget::button(
                        widget::text(tr(lang, "Open", "فتح"))
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .on_press(Message::CoreOpenLink(url.to_string()))
                ]
                .spacing(10)
                .align_y(Alignment::Center)
            )
            .padding(10),
            widget::vertical_space(),
        ]
        .height(Length::Fill)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .spacing(10)
    ]
    .padding(10)
    .into()
}

pub fn view_confirm<'a>(
    msg1: &'a str,
    msg2: &'a str,
    yes: &'a Message,
    no: &'a Message,
    lang: &str,
) -> Element<'a> {
    let t_white = |_: &LauncherTheme| widget::text::Style {
        color: Some(iced::Color::WHITE),
    };

    // `msg1`/`msg2` are dynamic fragments supplied by callers (other files); only the frame + Yes/No are localized here.
    let prompt = if lang == "ar" {
        format!("هل أنت متأكد أنك تريد {msg1}؟")
    } else {
        format!("Are you sure you want to {msg1}?")
    };

    column![
        widget::vertical_space(),
        widget::text(prompt)
            .size(20)
            .shaping(widget::text::Shaping::Advanced),
        widget::text(msg2).shaping(widget::text::Shaping::Advanced),
        row![
            widget::button(
                row![
                    icons::cross().style(t_white),
                    widget::text(tr(lang, "No", "لا"))
                        .style(t_white)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .align_y(Alignment::Center)
                .spacing(10)
                .padding(3),
            )
            .on_press(no.clone())
            .style(|_, status| {
                style_button_color(status, (0x72, 0x22, 0x24), (0x9f, 0x2c, 0x2f))
            }),
            widget::button(
                row![
                    icons::deselectall().style(t_white),
                    widget::text(tr(lang, "Yes", "نعم"))
                        .style(t_white)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .align_y(Alignment::Center)
                .spacing(10)
                .padding(3),
            )
            .on_press(yes.clone())
            .style(|_, status| {
                style_button_color(status, (0x3f, 0x6a, 0x31), (0x46, 0x7e, 0x35))
            }),
        ]
        .spacing(5)
        .wrap(),
        widget::vertical_space(),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fill)
    .padding(10)
    .spacing(10)
    .into()
}

fn style_button_color(
    status: widget::button::Status,
    a: (u8, u8, u8),
    h: (u8, u8, u8),
) -> widget::button::Style {
    let color = if let widget::button::Status::Hovered = status {
        iced::Color::from_rgb8(h.0, h.1, h.2)
    } else {
        iced::Color::from_rgb8(a.0, a.1, a.2)
    };

    let border = iced::Border {
        color,
        width: 2.0,
        radius: 8.0.into(),
    };

    widget::button::Style {
        background: Some(iced::Background::Color(color)),
        text_color: iced::Color::WHITE,
        border,
        ..Default::default()
    }
}

pub fn view_changelog(config: &LauncherConfig) -> Element<'static> {
    let lang = config.c_language();
    let back_msg = Message::MScreenOpen {
        message: None,
        clear_selection: true,
    };
    widget::scrollable(
        column![
            changelog(config),
            button_with_icon(icons::play_s(14), tr(lang, "Continue", "متابعة"), 15)
                .padding([10, 22])
                .style(LauncherTheme::style_button_primary)
                .on_press(back_msg),
        ]
        .padding(16)
        .spacing(12),
    )
    .style(LauncherTheme::style_scrollable_flat_extra_dark)
    .height(Length::Fill)
    .into()
}
