use iced::{
    Alignment, Length,
    widget::{self, row, tooltip::Position},
};
use ql_mod_manager::store::{ModConfig, ModId, ModIndex, QueryType, SelectedMod};

use crate::{
    icons,
    menu_renderer::{Element, FONT_MONO, tooltip, tr, tsubtitle},
    state::{ImageState, ManageModsMessage, MenuEditMods, Message, ModListEntry},
    stylesheet::{color::Color, styles::LauncherTheme},
};

const ICON_SIZE: f32 = 26.0;

impl MenuEditMods {
    pub(super) fn render_mod_entry<'a>(
        &'a self,
        entry: &'a ModListEntry,
        _size: iced::Size,
        images: &'a ImageState,
    ) -> Element<'a> {
        match entry {
            ModListEntry::Downloaded { id, config } => {
                self.render_downloaded_mod_entry(images, id, config)
            }
            ModListEntry::Local(local) => self.render_local_mod_entry(local),
        }
    }

    fn render_local_mod_entry<'a>(
        &'a self,
        local: &'a ql_mod_manager::store::LocalMod,
    ) -> Element<'a> {
        let file_name = &*local.0;
        let project_type = local.1;

        let is_enabled = !file_name.ends_with(".disabled");
        let is_selected = self
            .selection
            .selected_mods
            .contains(&SelectedMod::Local(local.clone()));

        let label = file_name.strip_suffix(".disabled").unwrap_or(file_name);

        let name_text = widget::text(label)
            .font(FONT_MONO)
            .shaping(widget::text::Shaping::Advanced)
            .size(13);

        let name: Element = if is_enabled {
            name_text
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .width(Length::Fill)
                .into()
        } else {
            widget::container(widget::stack!(
                name_text.style(|t: &LauncherTheme| t.style_text(Color::Mid)),
                row![
                    widget::horizontal_rule(1)
                        .style(|t: &LauncherTheme| t.style_rule(Color::Mid, 1))
                ]
                .height(Length::Fill)
                .align_y(Alignment::Center)
            ))
            .width(Length::Fill)
            .into()
        };

        let icon_tile = widget::container(icons::file_jar_s(15))
            .width(34)
            .height(34)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let local_badge = widget::container(
            widget::text(tr(&self.ui_lang, "Local", "محلي"))
                .size(11)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([3, 9])
        .style(LauncherTheme::style_badge_amber);

        mod_card_button(
            row![
                mod_toggler_or_indicator(
                    &self.ui_lang,
                    project_type,
                    None,
                    &self.file_data.mod_index,
                    move |_| ManageModsMessage::ToggleOneLocal(local.clone()).into(),
                    is_enabled,
                    true
                ),
                icon_tile,
                name,
                local_badge,
            ]
            .align_y(Alignment::Center)
            .spacing(12)
            .width(Length::Fill),
            is_selected,
            is_enabled,
            ManageModsMessage::SelectMod(local.0.clone(), None, project_type).into(),
        )
        .into()
    }

    fn render_downloaded_mod_entry<'a>(
        &'a self,
        images: &ImageState,
        id: &'a ModId,
        config: &'a ModConfig,
    ) -> Element<'a> {
        let is_enabled = config.enabled;
        let is_selected = self
            .selection
            .selected_mods
            .contains(&SelectedMod::Downloaded {
                name: config.name.clone(),
                id: (*id).clone(),
            });

        let icon_inner: Element<'_> = config.icon_url.as_ref().map_or_else(
            || icons::file_jar_s(15).into(),
            |url| images.view(Some(url), Some(ICON_SIZE), Some(ICON_SIZE)),
        );

        let icon_tile = widget::container(icon_inner)
            .width(34)
            .height(34)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let toggle: Element = mod_toggler_or_indicator(
            &self.ui_lang,
            config.project_type,
            Some(config),
            &self.file_data.mod_index,
            move |_| ManageModsMessage::ToggleOne(id.clone()).into(),
            is_enabled,
            config.manually_installed,
        );

        let is_enabled_ui = is_enabled || !config.project_type.is_toggleable();
        let name_text = widget::text(&*config.name)
            .shaping(widget::text::Shaping::Advanced)
            .size(14);

        let name: Element = if is_enabled_ui {
            name_text
                .width(Length::Fill)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .into()
        } else {
            widget::container(widget::stack!(
                name_text.style(|t: &LauncherTheme| t.style_text(Color::Mid)),
                row![
                    widget::horizontal_rule(1)
                        .style(|t: &LauncherTheme| t.style_rule(Color::Mid, 1))
                ]
                .height(Length::Fill)
                .align_y(Alignment::Center)
            ))
            .width(Length::Fill)
            .into()
        };

        let version_chip = widget::container(
            widget::text(&config.installed_version)
                .font(FONT_MONO)
                .size(11)
                .style(move |t: &LauncherTheme| {
                    t.style_text(if is_enabled_ui {
                        Color::Light
                    } else {
                        Color::Mid
                    })
                }),
        )
        .padding([4, 10])
        .style(LauncherTheme::style_card_inner);

        let update_btn: Option<Element<'a>> = self
            .updates
            .available
            .iter()
            .find(|(uid, _, _)| uid == id)
            .map(|(_, new_ver, _)| {
                let update_id = id.clone();
                let label = if self.ui_lang == "ar" {
                    format!("تحديث ↑ {new_ver}")
                } else {
                    format!("Update ↑ {new_ver}")
                };
                widget::button(
                    widget::text(label)
                        .size(11)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([4, 10])
                .style(LauncherTheme::style_button_primary)
                .on_press(ManageModsMessage::UpdateOne(update_id).into())
                .into()
            });

        let card_btn = mod_card_button(
            row![toggle, icon_tile, name]
                .push_maybe(update_btn)
                .push(version_chip)
                .align_y(Alignment::Center)
                .spacing(12)
                .width(Length::Fill),
            is_selected,
            is_enabled_ui,
            ManageModsMessage::SelectMod(
                config.name.clone(),
                Some(id.clone()),
                config.project_type,
            )
            .into(),
        );

        self.with_mod_right_click(id, config, card_btn).into()
    }

    fn with_mod_right_click<'a>(
        &self,
        id: &ModId,
        config: &ModConfig,
        entry: widget::Button<'a, Message, LauncherTheme>,
    ) -> widget::MouseArea<'a, Message, LauncherTheme> {
        let right_click_msg = ManageModsMessage::RightClick(id.clone()).into();

        widget::mouse_area(entry).on_right_press(
            if self.selection.selected_mods.len() > 1 && self.is_selected(id) {
                right_click_msg
            } else {
                Message::Multiple(vec![
                    ManageModsMessage::SelectEnsure(
                        config.name.clone(),
                        Some(id.clone()),
                        config.project_type,
                    )
                    .into(),
                    right_click_msg,
                ])
            },
        )
    }
}

fn mod_card_button<'a>(
    content: impl Into<Element<'a>>,
    is_selected: bool,
    is_enabled: bool,
    on_press: Message,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(content)
        .padding([10, 14])
        .width(Length::Fill)
        .style(move |t: &LauncherTheme, status| {
            let base_bg = if is_selected {
                t.accent_primary().scale_alpha(0.16)
            } else if is_enabled {
                t.get(Color::Dark)
            } else {
                t.get(Color::ExtraDark)
            };

            let bg = match status {
                widget::button::Status::Hovered => {
                    if is_selected {
                        t.accent_primary().scale_alpha(0.22)
                    } else {
                        t.get(Color::SecondDark)
                    }
                }
                widget::button::Status::Pressed => t.accent_primary().scale_alpha(0.24),
                _ => base_bg,
            };

            let border_color = if is_selected {
                t.accent_primary().scale_alpha(0.75)
            } else if matches!(status, widget::button::Status::Hovered) {
                t.accent_primary().scale_alpha(0.4)
            } else {
                t.get(Color::SecondDark)
            };

            widget::button::Style {
                background: Some(iced::Background::Color(bg)),
                text_color: t.get(Color::White),
                border: iced::Border {
                    color: border_color,
                    width: if is_selected { 1.4 } else { 1.0 },
                    radius: 12.0.into(),
                },
                shadow: iced::Shadow {
                    color: if is_selected {
                        t.accent_primary().scale_alpha(0.22)
                    } else {
                        iced::Color::from_rgba(0.0, 0.0, 0.0, 0.25)
                    },
                    offset: iced::Vector::new(0.0, 3.0),
                    blur_radius: if is_selected { 12.0 } else { 6.0 },
                },
            }
        })
        .on_press(on_press)
}

fn mod_toggler_or_indicator<'a>(
    lang: &'a str,
    project_type: QueryType,
    config: Option<&ModConfig>,
    index: &'a ModIndex,
    f: impl Fn(bool) -> Message + 'a,
    is_enabled: bool,
    manually_installed: bool,
) -> Element<'a> {
    match project_type {
        QueryType::Mods => {
            if manually_installed {
                return widget::container(widget::toggler(is_enabled).on_toggle(f).size(16))
                    .width(56)
                    .align_x(Alignment::Center)
                    .into();
            }
            let dep_badge = widget::container(
                widget::text(tr(lang, "Dep", "تبعية"))
                    .size(10)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([3, 8])
            .style(LauncherTheme::style_badge_violet);

            widget::container(tooltip(
                dep_badge,
                widget::column![
                    widget::text(format!(
                        "{}{}",
                        if is_enabled {
                            ""
                        } else {
                            tr(lang, "(Disabled) ", "(معطّل) ")
                        },
                        tr(lang, "Dependency of:", "تبعية لـ:")
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                    .size(12)
                    .style(tsubtitle)
                ]
                .extend(config.into_iter().flat_map(|n| {
                    n.dependents.iter().filter_map(|id| {
                        index
                            .mods
                            .get(id)
                            .map(|m| widget::text(&*m.name).size(13).into())
                    })
                }))
                .push(
                    widget::text(tr(
                        lang,
                        "\nTo enable/disable (not recommended),\ndo Right Click -> Toggle",
                        "\nللتعطيل/التفعيل (غير موصى به)،\nانقر بزر أيمن ← تبديل",
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                    .size(11)
                    .style(tsubtitle),
                ),
                Position::Right,
            ))
            .width(56)
            .align_x(Alignment::Center)
            .into()
        }
        QueryType::Shaders => type_pill(
            tr(lang, "Shader", "شيدر"),
            LauncherTheme::style_badge_amber,
        ),
        QueryType::ModPacks => type_pill(
            tr(lang, "Pack", "حزمة"),
            LauncherTheme::style_badge_violet,
        ),
        QueryType::DataPacks => type_pill(
            tr(lang, "Data", "بيانات"),
            LauncherTheme::style_badge,
        ),
        QueryType::ResourcePacks => type_pill(
            tr(lang, "Res", "موارد"),
            LauncherTheme::style_badge_green,
        ),
    }
}

fn type_pill<'a>(
    label: &'a str,
    style_fn: fn(&LauncherTheme) -> widget::container::Style,
) -> Element<'a> {
    widget::container(
        widget::container(
            widget::text(label)
                .size(10)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([3, 7])
        .style(style_fn),
    )
    .width(56)
    .align_x(Alignment::Center)
    .into()
}
