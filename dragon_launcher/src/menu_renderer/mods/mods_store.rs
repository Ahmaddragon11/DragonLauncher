use std::sync::Arc;

use iced::{
    Alignment, Length,
    widget::{self, column, horizontal_space, row},
};
use ql_core::Loader;
use ql_mod_manager::store::{Category, ModId, QueryType, SearchMod, SearchSort, StoreBackendType};

use crate::{
    config::ModStoreLayout,
    icons,
    menu_renderer::{
        Column, Element, FONT_MONO, ar_count, barthin, button_with_icon,
        mods::description::view_project_description_lang, onboarding::IMG_LOGO, tr, tsubtitle,
        view_info_message_lang,
    },
    state::{
        ImageState, InstallModsMessage, ManageModsMessage, MenuModsDownload, Message,
        ModCategoryState, ModOperation,
    },
    stylesheet::{color::Color, styles::LauncherTheme},
};

fn query_type_label(qt: QueryType, lang: &str) -> &'static str {
    match qt {
        QueryType::Mods => tr(lang, "Mods", "المودات"),
        QueryType::ModPacks => tr(lang, "Modpacks", "حزم المودات"),
        QueryType::ResourcePacks => tr(lang, "Resource Packs", "حزم الموارد"),
        QueryType::Shaders => tr(lang, "Shaders", "الشيدرز"),
        QueryType::DataPacks => tr(lang, "Data Packs", "حزم البيانات"),
    }
}

fn is_resolution_slug(slug: &str) -> bool {
    matches!(
        slug,
        "8x-" | "8x" | "16x" | "32x" | "48x" | "64x" | "128x" | "256x" | "512x+" | "512x"
    )
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LocalizedSort {
    sort: SearchSort,
    is_ar: bool,
}

impl std::fmt::Display for LocalizedSort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let lang = if self.is_ar { "ar" } else { "en" };
        f.write_str(self.sort.label(lang))
    }
}

impl MenuModsDownload {
    /// Renders the main store page, with the search bar,
    /// back button, filter sidebar, and customizable 1/2/3-col virtualized mod grid.
    fn view_main<'a>(
        &'a self,
        images: &'a ImageState,
        tick_timer: usize,
        window_width: f32,
    ) -> Element<'a> {
        let body = if self.ui_lang == "ar" {
            row![
                self.mods_display(images, tick_timer, window_width),
                self.get_side_panel(tick_timer),
            ]
        } else {
            row![
                self.get_side_panel(tick_timer),
                self.mods_display(images, tick_timer, window_width),
            ]
        };

        let base: Element<'a> = column![self.get_top_bar(), body.height(Length::Fill)]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        if let Some((mod_id, title)) = &self.pending_modpack_confirm {
            return widget::stack!(base, self.modpack_confirm_overlay(mod_id, title)).into();
        }
        base
    }

    fn modpack_confirm_overlay<'a>(&'a self, mod_id: &'a ModId, title: &'a str) -> Element<'a> {
        let lang = &self.ui_lang;
        let heading = if lang == "ar" {
            format!("تثبيت حزمة المودات: {title}")
        } else {
            format!("Install modpack: {title}")
        };
        let body_text = tr(
            lang,
            "This will download and install all mods and configuration overrides in this modpack into the current instance. It runs in the background so you can keep browsing.",
            "سيقوم هذا بتنزيل وتثبيت جميع المودات وإعدادات هذه الحزمة في النسخة الحالية. سيعمل في الخلفية ويمكنك متابعة التصفح.",
        );
        let confirm_id = mod_id.clone();

        let dialog_card = widget::mouse_area(
            widget::container(
                column![
                    row![
                        widget::container(icons::file_zip_s(18).style(|t: &LauncherTheme| {
                            widget::text::Style {
                                color: Some(t.accent_primary()),
                            }
                        }))
                        .width(40)
                        .height(40)
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .style(LauncherTheme::style_card_inner),
                        widget::text(heading)
                            .size(17)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    widget::text(body_text)
                        .size(13)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                    row![
                        widget::horizontal_space(),
                        widget::button(
                            widget::text(tr(lang, "Cancel", "إلغاء"))
                                .size(13)
                                .shaping(widget::text::Shaping::Advanced)
                        )
                        .padding([8, 16])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(InstallModsMessage::CancelModpackConfirm.into()),
                        button_with_icon(
                            icons::download_s(13),
                            tr(lang, "Install Modpack", "تثبيت الحزمة"),
                            13
                        )
                        .padding([8, 18])
                        .style(LauncherTheme::style_button_primary)
                        .on_press(InstallModsMessage::InstallModpack(confirm_id).into()),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                ]
                .spacing(16),
            )
            .padding(22)
            .max_width(480)
            .style(|t: &LauncherTheme| {
                let mut s = t.style_card_accent();
                s.background = Some(iced::Background::Color(t.get(Color::Dark)));
                s
            }),
        )
        .on_press(Message::Nothing);

        widget::mouse_area(
            widget::container(dialog_card)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_| widget::container::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgba(
                        0.0, 0.0, 0.0, 0.62,
                    ))),
                    ..Default::default()
                }),
        )
        .on_press(InstallModsMessage::CancelModpackConfirm.into())
        .into()
    }

    fn get_top_bar(&self) -> widget::Container<'_, Message, LauncherTheme> {
        let is_modrinth = self.backend == StoreBackendType::Modrinth;
        let is_cf = self.backend == StoreBackendType::Curseforge;
        let is_ar = self.ui_lang == "ar";

        let search_bar = widget::stack!(
            widget::text_input(
                tr(
                    &self.ui_lang,
                    "Search by name or keyword...",
                    "ابحث بالاسم أو كلمة مفتاحية...",
                ),
                &self.query,
            )
            .size(14)
            .padding([9, 14])
            .on_input(|n| InstallModsMessage::SearchInput(n).into()),
            column![
                widget::Row::new()
                    .push_maybe((!self.query.is_empty()).then(|| {
                        widget::button(icons::close_s(10))
                            .padding([4, 8])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(InstallModsMessage::SearchInput(String::new()).into())
                    }))
                    .align_y(Alignment::Center)
                    .height(Length::Fill)
            ]
            .padding(5)
            .width(Length::Fill)
            .align_x(if is_ar {
                Alignment::Start
            } else {
                Alignment::End
            })
        );

        let store_toggle = widget::container(
            row![
                widget::button(widget::text("CurseForge").size(13))
                    .padding([6, 14])
                    .style(move |t: &LauncherTheme, s| t.style_button_amber_pill(s, is_cf))
                    .on_press(
                        InstallModsMessage::ChangeBackend(StoreBackendType::Curseforge).into(),
                    ),
                widget::button(widget::text("Modrinth").size(13))
                    .padding([6, 14])
                    .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_modrinth))
                    .on_press(InstallModsMessage::ChangeBackend(StoreBackendType::Modrinth).into()),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding(3)
        .style(LauncherTheme::style_card_inner);

        widget::container(
            row![
                button_with_icon(icons::back_s(13), tr(&self.ui_lang, "Back", "رجوع"), 14)
                    .padding([8, 14])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(ManageModsMessage::Open.into()),
                widget::container(search_bar).width(Length::Fill),
                widget::text(tr(&self.ui_lang, "Store:", "المتجر:"))
                    .size(13)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                store_toggle,
            ]
            .align_y(Alignment::Center)
            .spacing(12),
        )
        .style(|n: &LauncherTheme| n.style_container_sharp_box(0.0, Color::ExtraDark))
        .padding([10, 16])
    }

    fn effective_cols(&self, window_width: f32) -> ModStoreLayout {
        let avail = window_width - 230.0;
        match self.layout {
            ModStoreLayout::Single => ModStoreLayout::Single,
            ModStoreLayout::Two => {
                if avail >= 660.0 {
                    ModStoreLayout::Two
                } else {
                    ModStoreLayout::Single
                }
            }
            ModStoreLayout::Three => {
                if avail >= 960.0 {
                    ModStoreLayout::Three
                } else if avail >= 660.0 {
                    ModStoreLayout::Two
                } else {
                    ModStoreLayout::Single
                }
            }
        }
    }

    fn mods_display<'a>(
        &'a self,
        images: &'a ImageState,
        tick_timer: usize,
        window_width: f32,
    ) -> Column<'a> {
        let lang = &self.ui_lang;
        let qt_label = query_type_label(self.query_type, lang);
        let is_ar = lang == "ar";

        let layout_btn = |mode: ModStoreLayout, label: &'static str| {
            let active = self.layout == mode;
            widget::button(
                widget::text(label)
                    .size(12)
                    .font(FONT_MONO)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([5, 10])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, active))
            .on_press(InstallModsMessage::ChangeLayout(mode).into())
        };

        let layout_switcher = widget::container(
            row![
                layout_btn(ModStoreLayout::Single, "1"),
                layout_btn(ModStoreLayout::Two, "2"),
                layout_btn(ModStoreLayout::Three, "3"),
            ]
            .spacing(3)
            .align_y(Alignment::Center),
        )
        .padding(3)
        .style(LauncherTheme::style_card_inner);

        let results_header: Element<'a> = self
            .results
            .as_ref()
            .filter(|results| !results.mods.is_empty())
            .map(|results| {
                let display_count = results.total_hits.unwrap_or(results.mods.len());
                let title = if is_ar {
                    let count_str = ar_count(
                        display_count,
                        "لا توجد نتائج",
                        "نتيجة واحدة",
                        "نتيجتان",
                        "نتائج",
                        "نتيجة",
                    );
                    format!("{count_str} في {qt_label}")
                } else {
                    format!("{display_count} {qt_label} found")
                };

                let sort_options: Vec<LocalizedSort> = SearchSort::ALL
                    .iter()
                    .copied()
                    .map(|sort| LocalizedSort { sort, is_ar })
                    .collect();
                let sort_picker = widget::pick_list(
                    sort_options,
                    Some(LocalizedSort {
                        sort: self.sort,
                        is_ar,
                    }),
                    |s| InstallModsMessage::ChangeSort(s.sort).into(),
                )
                .text_shaping(widget::text::Shaping::Advanced)
                .padding([6, 12]);

                widget::container(
                    row![
                        column![
                            widget::text(title)
                                .size(18)
                                .style(|t: &LauncherTheme| t.style_text(Color::White))
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(tr(
                                lang,
                                "Click a card for full details, or press Install directly.",
                                "انقر على البطاقة لعرض التفاصيل، أو اضغط تثبيت مباشرة.",
                            ))
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(3),
                        horizontal_space(),
                        widget::text(tr(lang, "Layout:", "العرض:"))
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        layout_switcher,
                        widget::text(tr(lang, "Sort by:", "الترتيب:"))
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                        sort_picker,
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([12, 16])
                .width(Length::Fill)
                .into()
            })
            .unwrap_or_else(|| widget::Space::with_height(0).into());

        // Fixed tree position for the scrollable so iced preserves scroll offset!
        let info_slot: Element<'a> = self
            .info_message
            .as_ref()
            .map(|msg| {
                view_info_message_lang(
                    msg,
                    InstallModsMessage::DismissInfoMessage.into(),
                    &self.ui_lang,
                )
                .into()
            })
            .unwrap_or_else(|| widget::Space::with_height(0).into());

        let downloads_slot: Element<'a> = self
            .background_downloads_banner(tick_timer)
            .unwrap_or_else(|| widget::Space::with_height(0).into());

        let effective = self.effective_cols(window_width);
        let mods_scroll = widget::scrollable(
            self.get_mods_list(images, tick_timer, effective)
                .padding([4, 16]),
        )
        .style(|theme: &LauncherTheme, status| theme.style_scrollable_flat_dark(status))
        .id(widget::scrollable::Id::new(
            "MenuModsDownload:main:mods_list",
        ))
        .height(Length::Fill)
        .width(Length::Fill)
        .spacing(0)
        .on_scroll(|viewport| InstallModsMessage::Scrolled(viewport).into());

        column![
            widget::container(self.mods_view_warnings()).width(Length::Fill),
            info_slot,
            downloads_slot,
            results_header,
            mods_scroll,
        ]
        .width(Length::Fill)
        .height(Length::Fill)
    }

    fn background_downloads_banner<'a>(&'a self, tick_timer: usize) -> Option<Element<'a>> {
        if self.mods_download_in_progress.is_empty() {
            return None;
        }

        let dots = ".".repeat((tick_timer % 3) + 1);
        let mut column = widget::Column::new()
            .push(
                widget::text(tr(
                    &self.ui_lang,
                    "Running in the background — you can keep browsing or go back:",
                    "يعمل في الخلفية — يمكنك متابعة التصفح أو الرجوع:",
                ))
                .size(12)
                .style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                })
                .shaping(widget::text::Shaping::Advanced),
            )
            .spacing(6);

        for (id, (title, operation)) in &self.mods_download_in_progress {
            let cancel_button = match (id, operation) {
                (ModId::Modrinth(_), ModOperation::Downloading) => self
                    .results
                    .as_ref()
                    .and_then(|results| results.mods.iter().position(|m| &m.get_id() == id))
                    .map(|i| {
                        widget::button(
                            widget::text(tr(&self.ui_lang, "Cancel", "إلغاء"))
                                .size(11)
                                .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([3, 10])
                        .style(LauncherTheme::style_button_danger)
                        .on_press(InstallModsMessage::Download(i).into())
                    }),
                _ => None,
            };

            let row = row![
                match operation {
                    ModOperation::Downloading => icons::download_s(12),
                    ModOperation::Deleting => icons::bin_s(12),
                },
                widget::text(format!("{}{dots}", &**title))
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .push_maybe(cancel_button);

            column = column.push(row);
        }

        Some(
            widget::container(
                widget::container(column)
                    .padding([10, 14])
                    .width(Length::Fill)
                    .style(LauncherTheme::style_card_accent),
            )
            .padding([8, 16])
            .width(Length::Fill)
            .into(),
        )
    }

    fn mods_view_warnings(&self) -> widget::Column<'static, Message, LauncherTheme> {
        let warn_box = |msg: &'static str| {
            widget::container(
                widget::container(
                    widget::text(msg)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([10, 14])
                .width(Length::Fill)
                .style(LauncherTheme::style_badge_amber),
            )
            .padding([6, 16])
            .width(Length::Fill)
        };

        widget::Column::new()
            .push_maybe(
                (self.query_type == QueryType::Shaders
                    && self.config.mod_type != Loader::OptiFine
                    && !self
                        .mod_index
                        .mods
                        .contains_key(&ModId::Modrinth(Arc::from("YL57xq9U")))
                    && !self
                        .mod_index
                        .mods
                        .contains_key(&ModId::Curseforge(Arc::from("455508"))))
                .then_some(warn_box(tr(
                    &self.ui_lang,
                    "No shader mod installed yet. Install Fabric + Sodium + Iris (recommended) or OptiFine to use shaders.",
                    "لا يوجد مود شيدرز مثبّت بعد. ثبّت Fabric + Sodium + Iris (موصى به) أو OptiFine لاستخدام الشيدرز.",
                ))),
            )
            .push_maybe(
                (self.query_type == QueryType::Mods && self.config.mod_type.is_vanilla())
                    .then_some(warn_box(tr(
                        &self.ui_lang,
                        "No mod loader installed yet. Install Fabric (recommended), Forge, Quilt or NeoForge from the Mods page to use mods.",
                        "لا يوجد محمّل مودات مثبّت بعد. ثبّت Fabric (موصى به) أو Forge أو Quilt أو NeoForge من صفحة المودات.",
                    ))),
            )
            .push_maybe(
                (self.query_type == QueryType::Mods && self.version_json.is_legacy_version())
                    .then_some(warn_box(tr(
                        &self.ui_lang,
                        "Heads up: installing mods for old Minecraft versions is experimental and may be broken.",
                        "تنبيه: تثبيت المودات لإصدارات ماين كرافت القديمة ميزة تجريبية وقد لا تعمل بشكل سليم.",
                    ))),
            )
    }

    fn get_side_panel(
        &'_ self,
        tick_timer: usize,
    ) -> widget::Scrollable<'_, Message, LauncherTheme> {
        let lang = &self.ui_lang;
        let nav_buttons = widget::column(QueryType::ALL.iter().map(|qt| {
            let is_selected = *qt == self.query_type;
            let icon = match qt {
                QueryType::Mods => icons::download_s(13),
                QueryType::ModPacks => icons::file_zip_s(13),
                QueryType::ResourcePacks => icons::folder_s(13),
                QueryType::Shaders => icons::globe_s(13),
                QueryType::DataPacks => icons::file_s(13),
            };
            widget::button(
                row![
                    icon,
                    widget::text(query_type_label(*qt, lang))
                        .size(13)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(9)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([9, 12])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_selected))
            .on_press(InstallModsMessage::ChangeQueryType(*qt).into())
            .into()
        }))
        .spacing(6);

        widget::scrollable(
            column![
                widget::text(tr(lang, "CONTENT TYPE", "نوع المحتوى"))
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                nav_buttons,
                widget::Space::with_height(10),
                self.categories.view(
                    self.backend,
                    self.force_open_source,
                    tick_timer,
                    lang,
                    self.query_type,
                ),
            ]
            .spacing(8)
            .padding(14),
        )
        .width(220)
        .height(Length::Fill)
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
    }

    fn get_mods_list<'a>(
        &'a self,
        images: &'a ImageState,
        tick_timer: usize,
        layout: ModStoreLayout,
    ) -> Column<'a> {
        if let Some(results) = self.results.as_ref() {
            if results.mods.is_empty() {
                let (action_label, action_message) = if self.query.is_empty() {
                    (
                        tr(&self.ui_lang, "Retry search", "إعادة البحث"),
                        InstallModsMessage::SearchInput(self.query.clone()),
                    )
                } else {
                    (
                        tr(&self.ui_lang, "Clear search", "مسح البحث"),
                        InstallModsMessage::SearchInput(String::new()),
                    )
                };
                column![
                    widget::container(
                        column![
                            widget::image(IMG_LOGO.clone()).width(72),
                            widget::text(tr(&self.ui_lang, "No results found.", "لا توجد نتائج."))
                                .size(17)
                                .style(|t: &LauncherTheme| t.style_text(Color::White))
                                .shaping(widget::text::Shaping::Advanced),
                            widget::text(tr(
                                &self.ui_lang,
                                "Try a different search term, switch content type, or clear some filters in the side panel.",
                                "جرّب كلمة بحث مختلفة، أو غيّر نوع المحتوى، أو ألغِ بعض الفلاتر من اللوحة الجانبية.",
                            ))
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                            widget::button(
                                widget::text(action_label)
                                    .size(13)
                                    .shaping(widget::text::Shaping::Advanced)
                            )
                            .padding([8, 16])
                            .style(LauncherTheme::style_button_primary)
                            .on_press(action_message.into()),
                        ]
                        .spacing(10)
                        .align_x(Alignment::Center),
                    )
                    .padding(32)
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .style(LauncherTheme::style_card),
                ]
            } else {
                // Virtualize the mod list so scrolling through 500+ mods only
                // builds and requests icons for the visible viewport + overscan!
                let (cols, card_height, row_spacing) = match layout {
                    ModStoreLayout::Single => (1usize, 116.0f32, 10.0f32),
                    ModStoreLayout::Two => (2usize, 136.0f32, 12.0f32),
                    ModStoreLayout::Three => (3usize, 212.0f32, 12.0f32),
                };
                let stride = card_height + row_spacing;
                let total_rows = results.mods.len().div_ceil(cols);
                let scroll_y = self.scroll_offset.y.max(0.0);
                let vh = self.viewport_height.max(540.0);

                let first_vis = (scroll_y / stride).floor().max(0.0) as usize;
                let vis_count = (vh / stride).ceil() as usize;
                let start_row = first_vis.saturating_sub(4).min(total_rows);
                let end_row = (first_vis + vis_count + 5).min(total_rows);

                let top_spacer = (start_row as f32) * stride;
                let bottom_spacer = (total_rows.saturating_sub(end_row) as f32) * stride;

                let mut list = widget::Column::new().spacing(row_spacing);
                if top_spacer > 0.5 {
                    list = list.push(widget::Space::with_height(top_spacer));
                }

                for r in start_row..end_row {
                    let base_idx = r * cols;
                    if cols == 1 {
                        if let Some(hit) = results.mods.get(base_idx) {
                            list = list.push(self.view_mod_card_single(
                                base_idx,
                                hit,
                                images,
                                results.backend,
                                tick_timer,
                                card_height,
                            ));
                        }
                    } else {
                        let mut grid_row = widget::Row::new().spacing(12).width(Length::Fill);
                        for c in 0..cols {
                            let idx = base_idx + c;
                            let cell: Element<'a> = if let Some(hit) = results.mods.get(idx) {
                                if cols == 3 {
                                    self.view_mod_card_three(
                                        idx,
                                        hit,
                                        images,
                                        results.backend,
                                        tick_timer,
                                        card_height,
                                    )
                                } else {
                                    self.view_mod_card_two(
                                        idx,
                                        hit,
                                        images,
                                        results.backend,
                                        tick_timer,
                                        card_height,
                                    )
                                }
                            } else {
                                widget::Space::new(Length::Fill, Length::Shrink).into()
                            };
                            grid_row = grid_row
                                .push(widget::container(cell).width(Length::FillPortion(1)));
                        }
                        list = list.push(grid_row);
                    }
                }

                if bottom_spacer > 0.5 {
                    list = list.push(widget::Space::with_height(bottom_spacer));
                }

                if self.is_loading_continuation {
                    let dots = ".".repeat((tick_timer % 3) + 1);
                    let loading = tr(&self.ui_lang, "Loading more", "جارٍ تحميل المزيد");
                    list = list.push(
                        widget::container(
                            widget::text(format!("{loading}{dots}"))
                                .size(13)
                                .style(|t: &LauncherTheme| widget::text::Style {
                                    color: Some(t.accent_primary()),
                                })
                                .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([12, 0])
                        .width(Length::Fill)
                        .align_x(Alignment::Center),
                    );
                }

                list.push(widget::Space::with_height(16))
            }
        } else {
            let dots = ".".repeat((tick_timer % 3) + 1);
            let loading = tr(&self.ui_lang, "Loading results", "جارٍ تحميل النتائج");
            let mut skeleton = widget::Column::new()
                .push(
                    widget::container(
                        row![
                            column![
                                widget::text(format!("{loading}{dots}"))
                                    .size(17)
                                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                                    .shaping(widget::text::Shaping::Advanced),
                                widget::text(tr(
                                    &self.ui_lang,
                                    "Fetching the latest projects from the store. If this takes long, check your connection and tap Retry.",
                                    "جارٍ جلب أحدث المشاريع من المتجر. إذا طال الانتظار، تحقق من اتصالك واضغط إعادة المحاولة.",
                                ))
                                .size(12)
                                .style(tsubtitle)
                                .shaping(widget::text::Shaping::Advanced),
                            ]
                            .spacing(4)
                            .width(Length::Fill),
                            widget::button(
                                widget::text(tr(&self.ui_lang, "Retry", "إعادة المحاولة"))
                                    .size(13)
                                    .shaping(widget::text::Shaping::Advanced),
                            )
                            .padding([8, 16])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(InstallModsMessage::SearchInput(self.query.clone()).into()),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                    )
                    .padding(16)
                    .width(Length::Fill)
                    .style(LauncherTheme::style_card),
                )
                .spacing(12);

            let cols = match layout {
                ModStoreLayout::Single => 1,
                ModStoreLayout::Two => 2,
                ModStoreLayout::Three => 3,
            };
            for _ in 0..3 {
                let mut r = widget::Row::new().spacing(12);
                for _ in 0..cols {
                    r = r.push(
                        widget::container(widget::Space::with_height(104))
                            .width(Length::FillPortion(1))
                            .style(LauncherTheme::style_card),
                    );
                }
                skeleton = skeleton.push(r);
            }

            skeleton
        }
    }

    fn mod_item_status(
        &self,
        hit: &SearchMod,
        backend: StoreBackendType,
    ) -> (bool, Option<ModOperation>) {
        let mod_id = ModId::from_pair(&hit.id, backend);
        let other_installed_id = self
            .mod_index
            .mods
            .iter()
            .find(|(_, n)| n.name == hit.title && n.project_source != backend)
            .map(|(id, _)| id);

        let is_installed = self.mod_index.mods.contains_key(&mod_id)
            || other_installed_id.is_some()
            || self.recently_installed.contains(&mod_id);
        let in_progress_op = self
            .mods_download_in_progress
            .get(&mod_id)
            .or_else(|| {
                other_installed_id.and_then(|id| self.mods_download_in_progress.get(id))
            })
            .map(|(_, op)| *op);
        (is_installed, in_progress_op)
    }

    fn status_badge<'a>(
        &'a self,
        is_installed: bool,
        in_progress_op: Option<ModOperation>,
    ) -> Option<Element<'a>> {
        if let Some(op) = in_progress_op {
            let text = match op {
                ModOperation::Downloading => tr(&self.ui_lang, "Downloading", "جارٍ التنزيل"),
                ModOperation::Deleting => tr(&self.ui_lang, "Removing", "جارٍ الإزالة"),
            };
            Some(
                widget::container(
                    widget::text(text)
                        .size(10)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([2, 7])
                .style(LauncherTheme::style_badge_amber)
                .into(),
            )
        } else if is_installed {
            Some(
                widget::container(
                    widget::text(tr(&self.ui_lang, "Installed", "مثبّت"))
                        .size(10)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([2, 7])
                .style(LauncherTheme::style_badge_green)
                .into(),
            )
        } else {
            None
        }
    }

    fn category_pills<'a>(hit: &'a SearchMod, max: usize) -> Option<Element<'a>> {
        (!hit.categories.is_empty()).then(|| {
            widget::row(hit.categories.iter().take(max).enumerate().map(|(idx, cat)| {
                let use_violet = idx % 2 == 1;
                widget::container(
                    widget::text(cat.as_str())
                        .size(10)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([2, 7])
                .style(move |t: &LauncherTheme| {
                    if use_violet {
                        t.style_badge_violet()
                    } else {
                        t.style_badge()
                    }
                })
                .into()
            }))
            .spacing(5)
            .into()
        })
    }

    /// 1-column rich showcase row with large 72×72 icon, full summary, and tags.
    fn view_mod_card_single<'a>(
        &'a self,
        i: usize,
        hit: &'a SearchMod,
        images: &'a ImageState,
        backend: StoreBackendType,
        tick_timer: usize,
        card_height: f32,
    ) -> Element<'a> {
        let (is_installed, in_progress_op) = self.mod_item_status(hit, backend);

        let icon = widget::container(images.view(hit.icon_url.as_deref(), Some(72.0), Some(72.0)))
            .width(82)
            .height(82)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let title_str = truncate_str(&hit.title, 56);
        let desc_short = truncate_str(&hit.description, 175);
        let tags_row = Self::category_pills(hit, 4);
        let status_badge = self.status_badge(is_installed, in_progress_op);

        let title_row = row![
            widget::text(title_str)
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
        ]
        .push_maybe(status_badge)
        .spacing(8)
        .align_y(Alignment::Center);

        let info_col = column![
            title_row,
            widget::text(desc_short)
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
        ]
        .push_maybe(tags_row)
        .spacing(6)
        .width(Length::Fill);

        let clickable_body = card_click_area(
            row![icon, info_col]
                .spacing(14)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            i,
        );

        let downloads_badge = downloads_pill(hit.downloads);
        let cta = action_cta(
            i,
            is_installed,
            in_progress_op,
            self.query_type,
            backend,
            tick_timer,
            &self.ui_lang,
        );

        let right_col = column![downloads_badge, widget::vertical_space(), cta]
            .spacing(8)
            .height(Length::Fill)
            .align_x(Alignment::End);

        let phase = LauncherTheme::pulse_wave(tick_timer);
        let is_active_dl = in_progress_op.is_some();

        widget::container(
            row![clickable_body, right_col]
                .spacing(14)
                .align_y(Alignment::Center),
        )
        .padding([12, 16])
        .width(Length::Fill)
        .height(card_height)
        .style(move |t: &LauncherTheme| {
            if is_active_dl {
                t.style_card_pulse(phase)
            } else {
                t.style_card()
            }
        })
        .into()
    }

    /// 2-column balanced glass card.
    fn view_mod_card_two<'a>(
        &'a self,
        i: usize,
        hit: &'a SearchMod,
        images: &'a ImageState,
        backend: StoreBackendType,
        tick_timer: usize,
        card_height: f32,
    ) -> Element<'a> {
        let (is_installed, in_progress_op) = self.mod_item_status(hit, backend);

        let icon = widget::container(images.view(hit.icon_url.as_deref(), Some(56.0), Some(56.0)))
            .width(64)
            .height(64)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let title_str = truncate_str(&hit.title, 28);
        let desc_short = truncate_str(&hit.description, 88);
        let tags_row = Self::category_pills(hit, 2);
        let status_badge = self.status_badge(is_installed, in_progress_op);

        let title_row = row![
            widget::text(title_str)
                .size(14)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
        ]
        .push_maybe(status_badge)
        .spacing(6)
        .align_y(Alignment::Center);

        let info_col = column![
            title_row,
            widget::text(desc_short)
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
        ]
        .push_maybe(tags_row)
        .spacing(5)
        .width(Length::Fill);

        let clickable_body = card_click_area(
            row![icon, info_col]
                .spacing(12)
                .align_y(Alignment::Start)
                .width(Length::Fill),
            i,
        );

        let downloads_badge = downloads_pill(hit.downloads);
        let cta = action_cta(
            i,
            is_installed,
            in_progress_op,
            self.query_type,
            backend,
            tick_timer,
            &self.ui_lang,
        );

        let right_col = column![downloads_badge, widget::vertical_space(), cta]
            .spacing(6)
            .height(Length::Fill)
            .align_x(Alignment::End);

        let phase = LauncherTheme::pulse_wave(tick_timer);
        let is_active_dl = in_progress_op.is_some();

        widget::container(
            row![clickable_body, right_col]
                .spacing(10)
                .align_y(Alignment::Start),
        )
        .padding(14)
        .width(Length::Fill)
        .height(card_height)
        .style(move |t: &LauncherTheme| {
            if is_active_dl {
                t.style_card_pulse(phase)
            } else {
                t.style_card()
            }
        })
        .into()
    }

    /// 3-column compact vertical grid card.
    fn view_mod_card_three<'a>(
        &'a self,
        i: usize,
        hit: &'a SearchMod,
        images: &'a ImageState,
        backend: StoreBackendType,
        tick_timer: usize,
        card_height: f32,
    ) -> Element<'a> {
        let (is_installed, in_progress_op) = self.mod_item_status(hit, backend);

        let icon = widget::container(images.view(hit.icon_url.as_deref(), Some(56.0), Some(56.0)))
            .width(64)
            .height(64)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let title_str = truncate_str(&hit.title, 24);
        let desc_short = truncate_str(&hit.description, 68);
        let status_badge = self.status_badge(is_installed, in_progress_op);

        let top_row = row![
            icon,
            column![
                widget::text(title_str)
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                downloads_pill(hit.downloads),
            ]
            .push_maybe(status_badge)
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let clickable_body = card_click_area(
            column![
                top_row,
                widget::text(desc_short)
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(8)
            .width(Length::Fill),
            i,
        );

        let cta = action_cta(
            i,
            is_installed,
            in_progress_op,
            self.query_type,
            backend,
            tick_timer,
            &self.ui_lang,
        );

        let phase = LauncherTheme::pulse_wave(tick_timer);
        let is_active_dl = in_progress_op.is_some();

        widget::container(
            column![
                clickable_body,
                widget::vertical_space(),
                row![horizontal_space(), cta].align_y(Alignment::Center),
            ]
            .spacing(8)
            .height(Length::Fill),
        )
        .padding(14)
        .width(Length::Fill)
        .height(card_height)
        .style(move |t: &LauncherTheme| {
            if is_active_dl {
                t.style_card_pulse(phase)
            } else {
                t.style_card()
            }
        })
        .into()
    }

    pub fn view<'a>(
        &'a self,
        images: &'a ImageState,
        tick_timer: usize,
        window_width: f32,
    ) -> Element<'a> {
        let (Some(selection), Some(results)) = (self.opened_mod, &self.results) else {
            return self.view_main(images, tick_timer, window_width);
        };
        let Some(hit) = results.mods.get(selection) else {
            return self.view_main(images, tick_timer, window_width);
        };
        let (is_installed, in_progress_op) = self.mod_item_status(hit, results.backend);
        let cta = action_cta(
            selection,
            is_installed,
            in_progress_op,
            self.query_type,
            results.backend,
            tick_timer,
            &self.ui_lang,
        );
        let desc = view_project_description_lang(
            Ok::<_, &str>(&self.description),
            results.backend,
            InstallModsMessage::BackToMainScreen,
            hit,
            images,
            tick_timer,
            &self.ui_lang,
            Some(cta),
        );
        if let Some((mod_id, title)) = &self.pending_modpack_confirm {
            return widget::stack!(desc, self.modpack_confirm_overlay(mod_id, title)).into();
        }
        desc
    }
}

fn card_click_area<'a>(content: impl Into<Element<'a>>, i: usize) -> Element<'a> {
    widget::button(content)
        .padding(0)
        .width(Length::Fill)
        .style(|t: &LauncherTheme, status| match status {
            widget::button::Status::Hovered => widget::button::Style {
                background: Some(iced::Background::Color(t.accent_primary().scale_alpha(0.06))),
                text_color: t.get(Color::White),
                border: iced::Border {
                    color: iced::Color::TRANSPARENT,
                    width: 0.0,
                    radius: 8.0.into(),
                },
                shadow: iced::Shadow::default(),
            },
            _ => widget::button::Style {
                background: None,
                text_color: t.get(Color::White),
                border: iced::Border::default(),
                shadow: iced::Shadow::default(),
            },
        })
        .on_press(InstallModsMessage::Click(i).into())
        .into()
}

fn downloads_pill(downloads: usize) -> Element<'static> {
    row![
        icons::download_s(11).style(|t: &LauncherTheme| widget::text::Style {
            color: Some(t.accent_amber()),
        }),
        widget::text(format_downloads(downloads))
            .size(12)
            .font(FONT_MONO)
            .style(|t: &LauncherTheme| widget::text::Style {
                color: Some(t.accent_amber()),
            }),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .into()
}

impl ModCategoryState {
    fn view(
        &self,
        backend: StoreBackendType,
        open_source: bool,
        tick_timer: usize,
        lang: &str,
        query_type: QueryType,
    ) -> Column<'_> {
        let category_view: Element = match &self.categories {
            Ok(n) if n.is_empty() => {
                let dots = ".".repeat((tick_timer % 3) + 1);
                let loading = tr(lang, "Loading", "جارٍ التحميل");
                widget::text(format!("{loading}{dots}"))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced)
                    .into()
            }
            Ok(n) => {
                let mut res_chips: Vec<&Category> = Vec::new();
                let mut regular_cats: Vec<&Category> = Vec::new();
                for cat in n {
                    if cat.is_usable && is_resolution_slug(&cat.slug) {
                        res_chips.push(cat);
                    } else if !cat.is_usable
                        && cat.name.eq_ignore_ascii_case("resolutions")
                        && !cat.children.is_empty()
                    {
                        for child in &cat.children {
                            res_chips.push(child);
                        }
                    } else {
                        regular_cats.push(cat);
                    }
                }

                let mut col = widget::Column::new().spacing(8);
                if !res_chips.is_empty() {
                    col = col.push(
                        widget::text(tr(lang, "Resolutions", "الدقّة"))
                            .size(12)
                            .style(|t: &LauncherTheme| t.style_text(Color::Light))
                            .shaping(widget::text::Shaping::Advanced),
                    );
                    col = col.push(
                        widget::row(res_chips.into_iter().map(|cat| {
                            let selected = self.selected.contains(&cat.slug);
                            let slug = cat.slug.clone();
                            widget::button(
                                widget::text(&cat.name)
                                    .size(11)
                                    .shaping(widget::text::Shaping::Advanced),
                            )
                            .padding([4, 9])
                            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, selected))
                            .on_press(InstallModsMessage::CategoriesToggle(slug).into())
                            .into()
                        }))
                        .spacing(5)
                        .wrap(),
                    );
                }
                if !regular_cats.is_empty() {
                    col = col.push(
                        widget::column(regular_cats.into_iter().map(|c| self.view_category(c).into()))
                            .spacing(4),
                    );
                }
                col.into()
            }
            Err(err) => column![
                widget::text(err)
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::button(
                    widget::text(tr(lang, "Retry", "إعادة المحاولة"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                )
                .padding([5, 10])
                .style(LauncherTheme::style_button_glass)
                .on_press(InstallModsMessage::ChangeQueryType(query_type).into()),
            ]
            .spacing(6)
            .into(),
        };

        let show_any_all = backend.can_pick_any_or_all();
        let active_filters = self.selected.len() + usize::from(open_source);

        column![
            row![
                icons::filter_s(13).style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                }),
                widget::text(tr(lang, "FILTERS", "الفلاتر"))
                    .size(11)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .push_maybe((active_filters > 0).then(|| {
                widget::container(widget::text(active_filters.to_string()).size(10).font(FONT_MONO))
                    .padding([1, 6])
                    .style(LauncherTheme::style_badge)
            }))
            .push(horizontal_space())
            .push_maybe(show_any_all.then(|| {
                row![
                    widget::button(
                        widget::text(tr(lang, "All", "جميعها"))
                            .size(10)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([2, 7])
                    .style(move |t: &LauncherTheme, s| t.style_button_pill(s, self.use_all))
                    .on_press(InstallModsMessage::CategoriesUseAll(true).into()),
                    widget::button(
                        widget::text(tr(lang, "Any", "أحدها"))
                            .size(10)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([2, 7])
                    .style(move |t: &LauncherTheme, s| t.style_button_pill(s, !self.use_all))
                    .on_press(InstallModsMessage::CategoriesUseAll(false).into()),
                ]
                .spacing(3)
            }))
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .push_maybe(backend.can_filter_open_source().then(|| {
            widget::checkbox(
                tr(lang, "Open-source only", "مفتوح المصدر فقط"),
                open_source,
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .size(13)
            .text_size(12)
            .style(|n: &LauncherTheme, s| n.style_checkbox(s, Some(Color::Light)))
            .on_toggle(|n| InstallModsMessage::ForceOpenSource(n).into())
        }))
        .push(category_view)
        .spacing(8)
    }

    fn view_category<'a>(&'a self, category: &'a Category) -> Column<'a> {
        widget::Column::new()
            .push_maybe(category.is_usable.then(|| {
                widget::checkbox(&category.name, self.selected.contains(&category.slug))
                    .text_shaping(widget::text::Shaping::Advanced)
                    .on_toggle(|_| {
                        InstallModsMessage::CategoriesToggle(category.slug.clone()).into()
                    })
                    .size(13)
                    .text_size(13)
                    .style(|n: &LauncherTheme, s| n.style_checkbox(s, Some(Color::Light)))
            }))
            .push_maybe((!category.is_usable).then(|| {
                widget::text(&category.name)
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced)
            }))
            .push_maybe((!category.children.is_empty()).then(|| {
                widget::stack!(
                    row![
                        widget::Space::with_width(10),
                        widget::column(
                            category
                                .children
                                .iter()
                                .map(|n| self.view_category(n).into())
                        )
                        .spacing(3)
                    ],
                    widget::vertical_rule(1).style(barthin)
                )
            }))
            .spacing(3)
    }
}

pub(crate) fn format_downloads(downloads: usize) -> String {
    if downloads < 1_000 {
        downloads.to_string()
    } else if downloads < 10_000 {
        format!("{:.1}K", downloads as f32 / 1_000.0)
    } else if downloads < 1_000_000 {
        format!("{}K", downloads / 1_000)
    } else if downloads < 10_000_000 {
        format!("{:.1}M", downloads as f32 / 1_000_000.0)
    } else {
        format!("{}M", downloads / 1_000_000)
    }
}

fn action_cta(
    i: usize,
    is_installed: bool,
    in_progress: Option<ModOperation>,
    query_type: QueryType,
    backend: StoreBackendType,
    tick_timer: usize,
    lang: &str,
) -> Element<'static> {
    let phase = LauncherTheme::pulse_wave(tick_timer);
    let dots = ".".repeat((tick_timer % 3) + 1);

    if let Some(op) = in_progress {
        let (icon, label, can_cancel) = match op {
            ModOperation::Deleting => (
                icons::bin_s(12),
                format!("{}{dots}", tr(lang, "Removing", "جارٍ الإزالة")),
                false,
            ),
            ModOperation::Downloading => (
                icons::download_s(12),
                format!("{}{dots}", tr(lang, "Downloading", "جارٍ التنزيل")),
                backend == StoreBackendType::Modrinth,
            ),
        };
        let status_pill = widget::container(
            row![
                icon,
                widget::text(label)
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 12])
        .style(move |t: &LauncherTheme| t.style_card_pulse(phase));

        if can_cancel {
            row![
                status_pill,
                widget::button(icons::close_s(10))
                    .padding([7, 9])
                    .style(LauncherTheme::style_button_danger)
                    .on_press(InstallModsMessage::Download(i).into()),
            ]
            .spacing(5)
            .align_y(Alignment::Center)
            .into()
        } else {
            status_pill.into()
        }
    } else if is_installed {
        if query_type == QueryType::ModPacks {
            widget::container(
                row![
                    icons::checkmark_s(12),
                    widget::text(tr(lang, "Installed", "تم التثبيت"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 13])
            .style(LauncherTheme::style_badge_green)
            .into()
        } else {
            widget::button(
                row![
                    icons::bin_s(12),
                    widget::text(tr(lang, "Uninstall", "إزالة"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 12])
            .style(LauncherTheme::style_button_danger)
            .on_press(InstallModsMessage::Uninstall(i).into())
            .into()
        }
    } else {
        widget::button(
            row![
                icons::download_s(12),
                widget::text(tr(lang, "Install", "تثبيت"))
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 14])
        .style(LauncherTheme::style_button_primary)
        .on_press(InstallModsMessage::Download(i).into())
        .into()
    }
}
