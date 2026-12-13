use frostmark::{MarkState, MarkWidget};
use iced::{
    Alignment, Length,
    widget::{self, column, horizontal_space, row, text::Wrapping},
};
use ql_mod_manager::store::{SearchMod, StoreBackendType};

use crate::{
    icons,
    menu_renderer::{
        Element, FONT_DEFAULT, FONT_MONO, button_with_icon, mods::mods_store::format_downloads,
        tooltip, tr, tsubtitle,
    },
    state::{
        ImageState, InstallModsMessage, ManageModsMessage, MenuModDescription, Message,
        ModDescriptionMessage,
    },
    stylesheet::{color::Color, styles::LauncherTheme},
};

impl MenuModDescription {
    pub fn view<'a>(&'a self, images: &'a ImageState, tick_timer: usize) -> Element<'a> {
        let lang = &self.ui_lang;
        let Some(details) = &self.details else {
            let dots = ".".repeat((tick_timer % 3) + 1);
            let loading = if lang == "ar" {
                format!("جارٍ تحميل تفاصيل المود{dots}")
            } else {
                format!("Loading mod details{dots}")
            };
            return widget::container(
                widget::container(
                    column![
                        button_with_icon(icons::back_s(12), tr(lang, "Back", "رجوع"), 13)
                            .padding([7, 14])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(ManageModsMessage::Open.into()),
                        widget::text(loading)
                            .size(16)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(16),
                )
                .padding(24)
                .style(LauncherTheme::style_card),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into();
        };

        view_project_description_inner(
            self.description.as_ref(),
            self.mod_id.get_backend(),
            ManageModsMessage::Open,
            |n| ModDescriptionMessage::TickDesc(n).into(),
            details,
            images,
            tick_timer,
            lang,
            None,
        )
    }
}

/// Renders the redesigned mod description page (from the mod store).
#[allow(clippy::too_many_arguments)]
pub fn view_project_description_lang<'a, T: iced::advanced::text::IntoFragment<'a>>(
    description: Result<&'a Option<MarkState>, T>,
    backend: StoreBackendType,
    back_msg: impl Into<Message>,
    hit: &'a SearchMod,
    images: &'a ImageState,
    tick_timer: usize,
    lang: &str,
    action_button: Option<Element<'a>>,
) -> Element<'a> {
    view_project_description_inner(
        description,
        backend,
        back_msg,
        |n| InstallModsMessage::TickDesc(n).into(),
        hit,
        images,
        tick_timer,
        lang,
        action_button,
    )
}

#[allow(clippy::too_many_arguments)]
fn view_project_description_inner<'a, T: iced::advanced::text::IntoFragment<'a>>(
    description: Result<&'a Option<MarkState>, T>,
    backend: StoreBackendType,
    back_msg: impl Into<Message>,
    on_tick: impl Fn(frostmark::UpdateMsg) -> Message + 'static,
    hit: &'a SearchMod,
    images: &'a ImageState,
    tick_timer: usize,
    lang: &str,
    action_button: Option<Element<'a>>,
) -> Element<'a> {
    let is_ar = lang == "ar";
    let markdown_description: Element = match description {
        Ok(Some(desc)) => MarkWidget::new(desc)
            .on_clicking_link(Message::CoreOpenLink)
            .on_drawing_image(|img| images.view(Some(img.url), img.width, img.height))
            .on_updating_state(on_tick)
            .font(FONT_DEFAULT)
            .font_mono(FONT_MONO)
            .into(),
        Ok(None) => {
            let dots = ".".repeat((tick_timer % 3) + 1);
            let loading = if is_ar {
                format!("جارٍ تحميل وصف المود{dots}")
            } else {
                format!("Loading mod description{dots}")
            };
            widget::container(
                widget::text(loading)
                    .size(14)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([24, 8])
            .into()
        }
        Err(err) => widget::container(
            column![
                widget::text(tr(lang, "Failed to load description", "تعذّر تحميل الوصف"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(err)
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Go back and try again, or use \"Open Mod Page\" above to view it in your browser.",
                    "ارجع وحاول مرة أخرى، أو استخدم «فتح صفحة المود» أعلاه لعرضه في المتصفح."
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .padding(14),
        )
        .style(LauncherTheme::style_card_inner)
        .into(),
    };

    let url = format!(
        "{}{}/{}",
        match backend {
            StoreBackendType::Modrinth => "https://modrinth.com/",
            StoreBackendType::Curseforge => "https://www.curseforge.com/minecraft/",
        },
        hit.project_type,
        hit.internal_name
    );

    let store_badge = match backend {
        StoreBackendType::Curseforge => widget::container(widget::text("CurseForge").size(11))
            .padding([3, 10])
            .style(LauncherTheme::style_badge_amber),
        StoreBackendType::Modrinth => widget::container(widget::text("Modrinth").size(11))
            .padding([3, 10])
            .style(LauncherTheme::style_badge_green),
    };

    let top_bar = widget::container(
        row![
            button_with_icon(icons::back_s(12), tr(lang, "Back", "رجوع"), 13)
                .padding([7, 14])
                .style(LauncherTheme::style_button_glass)
                .on_press(back_msg.into()),
            store_badge,
            horizontal_space(),
            widget::tooltip(
                button_with_icon(
                    icons::globe_s(12),
                    tr(lang, "Open Mod Page", "فتح صفحة المود"),
                    13
                )
                .padding([7, 12])
                .style(LauncherTheme::style_button_glass)
                .on_press(Message::CoreOpenLink(url.clone())),
                widget::text(url).size(12),
                widget::tooltip::Position::Bottom
            )
            .style(|n| n.style_container_sharp_box(0.0, Color::ExtraDark)),
            widget::button(
                widget::text(tr(lang, "Copy ID", "نسخ المعرّف"))
                    .size(13)
                    .wrapping(Wrapping::None)
                    .shaping(widget::text::Shaping::Advanced)
            )
            .padding([7, 12])
            .style(LauncherTheme::style_button_glass)
            .on_press_with(|| Message::CoreCopyText(hit.id.to_string())),
        ]
        .align_y(Alignment::Center)
        .spacing(10),
    )
    .style(|n: &LauncherTheme| n.style_container_sharp_box(0.0, Color::ExtraDark))
    .padding([10, 16]);

    // Hero Mod Showcase Card
    let hero_icon = widget::container(images.view(hit.icon_url.as_deref(), Some(74.0), Some(74.0)))
        .width(86)
        .height(86)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(LauncherTheme::style_card_inner);

    let downloads_pill = widget::container(
        row![
            icons::download_s(12).style(|t: &LauncherTheme| widget::text::Style {
                color: Some(t.accent_amber()),
            }),
            widget::text(format_downloads(hit.downloads))
                .size(12)
                .font(FONT_MONO)
                .style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_amber()),
                }),
            widget::text(tr(lang, "downloads", "تنزيل"))
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .padding([4, 10])
    .style(LauncherTheme::style_card_inner);

    let tags_row: Option<Element<'a>> = (!hit.categories.is_empty()).then(|| {
        widget::row(hit.categories.iter().take(6).enumerate().map(|(idx, cat)| {
            let use_violet = idx % 2 == 1;
            widget::container(
                widget::text(cat.as_str())
                    .size(11)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([3, 9])
            .style(move |t: &LauncherTheme| {
                if use_violet {
                    t.style_badge_violet()
                } else {
                    t.style_badge()
                }
            })
            .into()
        }))
        .spacing(6)
        .wrap()
        .into()
    });

    let hero_info = column![
        widget::text(&*hit.title)
            .size(22)
            .style(|t: &LauncherTheme| t.style_text(Color::White))
            .shaping(widget::text::Shaping::Advanced),
        widget::text(&hit.description)
            .size(13)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        row![downloads_pill]
            .push_maybe(tags_row)
            .spacing(8)
            .align_y(Alignment::Center)
            .wrap(),
    ]
    .spacing(8)
    .width(Length::Fill);

    let hero_card = widget::container(
        widget::container(
            row![hero_icon, hero_info]
                .push_maybe(action_button)
                .spacing(16)
                .align_y(Alignment::Center),
        )
        .padding([16, 20])
        .width(Length::Fill)
        .style(LauncherTheme::style_card_accent),
    )
    .padding([12, 16]);

    // Primary Overview Card
    let overview_pane = widget::scrollable(
        widget::container(
            widget::container(
                column![
                    widget::text(tr(lang, "Overview", "نظرة عامة"))
                        .size(15)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    markdown_description,
                ]
                .spacing(12),
            )
            .padding(20)
            .width(Length::Fill)
            .style(LauncherTheme::style_card),
        )
        .padding([4, 16]),
    )
    .width(Length::FillPortion(5))
    .height(Length::Fill)
    .style(LauncherTheme::style_scrollable_flat_dark);

    // Secondary Sidebar (Links + Gallery cards — no stray empty dividers!)
    let mut info_cards = widget::Column::new().spacing(12);

    if !hit.urls.is_empty() {
        let links_card = widget::container(
            column![
                widget::text(tr(lang, "Links & Resources", "الروابط والمصادر"))
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::column(hit.urls.iter().map(|(kind, link_url)| {
                    tooltip(
                        widget::button(
                            row![
                                icons::globe_s(12),
                                widget::text(format!("{kind}"))
                                    .size(13)
                                    .width(Length::Fill)
                                    .shaping(widget::text::Shaping::Advanced),
                                widget::text("→").size(12).style(tsubtitle),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(LauncherTheme::style_button_glass)
                        .on_press_with(|| Message::CoreOpenLink(link_url.clone())),
                        widget::text(link_url).size(12),
                        if is_ar {
                            widget::tooltip::Position::Right
                        } else {
                            widget::tooltip::Position::Left
                        },
                    )
                    .into()
                }))
                .spacing(6),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(LauncherTheme::style_card);
        info_cards = info_cards.push(links_card);
    }

    if !hit.gallery.is_empty() {
        let gallery_card = widget::container(
            column![
                widget::text(tr(lang, "Gallery", "معرض الصور"))
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(lang, "Hover to preview larger", "مرّر المؤشر للمعاينة بحجم أكبر"))
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::column(hit.gallery.iter().map(|n| {
                    let img = || images.view(Some(&n.url), None, None);
                    widget::container(
                        column![widget::tooltip(
                            img(),
                            img(),
                            if is_ar {
                                widget::tooltip::Position::Right
                            } else {
                                widget::tooltip::Position::Left
                            },
                        )]
                        .push_maybe(n.title.as_deref().map(|t| {
                            widget::text(t)
                                .size(13)
                                .style(|th: &LauncherTheme| th.style_text(Color::White))
                                .shaping(widget::text::Shaping::Advanced)
                        }))
                        .push_maybe(n.description.as_deref().map(|d| {
                            widget::text(d)
                                .size(11)
                                .style(tsubtitle)
                                .shaping(widget::text::Shaping::Advanced)
                        }))
                        .spacing(6),
                    )
                    .padding(8)
                    .width(Length::Fill)
                    .style(LauncherTheme::style_card_inner)
                    .into()
                }))
                .spacing(12),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(LauncherTheme::style_card);
        info_cards = info_cards.push(gallery_card);
    }

    let has_sidebar = !hit.urls.is_empty() || !hit.gallery.is_empty();
    let content_body: Element<'a> = if has_sidebar {
        let side_pane = widget::scrollable(widget::container(info_cards).padding([4, 14]))
            .width(Length::FillPortion(2))
            .height(Length::Fill)
            .style(LauncherTheme::style_scrollable_flat_extra_dark);
        if is_ar {
            row![side_pane, overview_pane].height(Length::Fill).into()
        } else {
            row![overview_pane, side_pane].height(Length::Fill).into()
        }
    } else {
        overview_pane.width(Length::Fill).into()
    };

    column![top_bar, hero_card, content_body]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
