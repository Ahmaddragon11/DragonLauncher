use std::sync::Arc;

use iced::{
    Alignment, Length,
    widget::{self, column, horizontal_space, row},
};
use ql_core::Loader;
use ql_mod_manager::store::{Category, ModId, QueryType, SearchMod, SearchSort, StoreBackendType};

use crate::{
    icons,
    menu_renderer::{
        Column, Element, FONT_MONO, barthin, button_with_icon,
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
    /// back button, filter sidebar, and 2-column responsive mod card grid.
    fn view_main<'a>(
        &'a self,
        images: &'a ImageState,
        tick_timer: usize,
        window_width: f32,
    ) -> Element<'a> {
        let body = if self.ui_lang == "ar" {
            row![
                self.mods_display(images, tick_timer, window_width),
                widget::vertical_rule(1).style(barthin),
                self.get_side_panel(tick_timer),
            ]
        } else {
            row![
                self.get_side_panel(tick_timer),
                widget::vertical_rule(1).style(barthin),
                self.mods_display(images, tick_timer, window_width),
            ]
        };

        let base: Element<'a> = column![
            self.get_top_bar(),
            widget::horizontal_rule(1).style(barthin),
            body.height(Length::Fill)
        ]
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

        widget::container(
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
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_| widget::container::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgba(
                0.0, 0.0, 0.0, 0.62,
            ))),
            ..Default::default()
        })
        .into()
    }

    fn get_top_bar(&self) -> widget::Container<'_, Message, LauncherTheme> {
        let is_modrinth = self.backend == StoreBackendType::Modrinth;
        let is_cf = self.backend == StoreBackendType::Curseforge;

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
            .align_x(Alignment::End)
        );

        let store_toggle = widget::container(
            row![
                widget::button(widget::text("Modrinth").size(13))
                    .padding([6, 14])
                    .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_modrinth))
                    .on_press(InstallModsMessage::ChangeBackend(StoreBackendType::Modrinth).into()),
                widget::button(widget::text("CurseForge").size(13))
                    .padding([6, 14])
                    .style(move |t: &LauncherTheme, s| t.style_button_amber_pill(s, is_cf))
                    .on_press(
                        InstallModsMessage::ChangeBackend(StoreBackendType::Curseforge).into(),
                    ),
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

    fn mods_display<'a>(
        &'a self,
        images: &'a ImageState,
        tick_timer: usize,
        window_width: f32,
    ) -> Column<'a> {
        let lang = &self.ui_lang;
        let qt_label = query_type_label(self.query_type, lang);
        let is_ar = lang == "ar";

        let results_header: Element<'a> = self
            .results
            .as_ref()
            .filter(|results| !results.mods.is_empty())
            .map(|results| {
                let display_count = results.total_hits.unwrap_or(results.mods.len());
                let title = if is_ar {
                    format!("{display_count} نتيجة في {qt_label}")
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

        // Fixed tree position for the scrollable! Putting warnings, info
        // banner, background downloads banner, and header inside constant
        // slots guarantees the scrollable's child index NEVER shifts when a
        // download starts or finishes, so iced preserves the scroll offset.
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

        let two_cols = (window_width - 230.0) >= 680.0;
        let mods_scroll = widget::scrollable(
            self.get_mods_list(images, tick_timer, two_cols)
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

    /// Persistent, non-blocking indicator for downloads/deletions
    /// running in the background.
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
                        "تنبيه: تثبيت المودات لإصدارات ماين كرافت القديمة تجريبي وقد يكون معطّلًا.",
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
                widget::Space::with_height(4),
                widget::horizontal_rule(1).style(barthin),
                widget::Space::with_height(4),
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
        two_cols: bool,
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
                let mut list = if two_cols {
                    let mut rows_col = widget::Column::new().spacing(12);
                    let mut idx = 0;
                    while idx < results.mods.len() {
                        let left = self.view_mod_card(
                            idx,
                            &results.mods[idx],
                            images,
                            results.backend,
                            tick_timer,
                        );
                        let right: Element<'a> = if idx + 1 < results.mods.len() {
                            self.view_mod_card(
                                idx + 1,
                                &results.mods[idx + 1],
                                images,
                                results.backend,
                                tick_timer,
                            )
                        } else {
                            widget::Space::new(Length::Fill, Length::Shrink).into()
                        };
                        rows_col = rows_col.push(
                            row![
                                widget::container(left).width(Length::FillPortion(1)),
                                widget::container(right).width(Length::FillPortion(1)),
                            ]
                            .spacing(12)
                            .width(Length::Fill),
                        );
                        idx += 2;
                    }
                    rows_col
                } else {
                    widget::column(results.mods.iter().enumerate().map(|(i, hit)| {
                        self.view_mod_card(i, hit, images, results.backend, tick_timer)
                    }))
                    .spacing(10)
                };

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

            for _ in 0..3 {
                let placeholder = || {
                    widget::container(widget::Space::with_height(96))
                        .width(Length::FillPortion(1))
                        .style(LauncherTheme::style_card)
                };
                if two_cols {
                    skeleton = skeleton.push(row![placeholder(), placeholder()].spacing(12));
                } else {
                    skeleton = skeleton.push(placeholder());
                }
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

    /// Renders a single glass mod card (Mockup 3 style):
    /// Icon left | Title + description + category pills middle | Gold downloads + Install CTA right.
    fn view_mod_card<'a>(
        &'a self,
        i: usize,
        hit: &'a SearchMod,
        images: &'a ImageState,
        backend: StoreBackendType,
        tick_timer: usize,
    ) -> Element<'a> {
        let (is_installed, in_progress_op) = self.mod_item_status(hit, backend);

        let icon = widget::container(images.view(hit.icon_url.as_deref(), Some(52.0), Some(52.0)))
            .width(60)
            .height(60)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner);

        let desc_short = truncate_str(&hit.description, 108);

        let tags_row: Option<Element<'a>> = (!hit.categories.is_empty()).then(|| {
            widget::row(hit.categories.iter().take(3).enumerate().map(|(idx, cat)| {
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
            .wrap()
            .into()
        });

        let status_badge: Option<Element<'a>> = if let Some(op) = in_progress_op {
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
        };

        let title_row = row![
            widget::text(&*hit.title)
                .size(15)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .wrapping(widget::text::Wrapping::None)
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
        .spacing(6)
        .width(Length::Fill);

        let clickable_body = widget::button(
            row![icon, info_col]
                .spacing(12)
                .align_y(Alignment::Start)
                .width(Length::Fill),
        )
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
        .on_press(InstallModsMessage::Click(i).into());

        let downloads_badge = row![
            icons::download_s(11).style(|t: &LauncherTheme| widget::text::Style {
                color: Some(t.accent_amber()),
            }),
            widget::text(format_downloads(hit.downloads))
                .size(12)
                .font(FONT_MONO)
                .style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_amber()),
                }),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        let cta = action_cta(
            i,
            is_installed,
            in_progress_op,
            self.query_type,
            backend,
            tick_timer,
            &self.ui_lang,
        );

        let right_col = column![downloads_badge, widget::Space::with_height(16), cta]
            .spacing(8)
            .align_x(Alignment::End);

        let phase = LauncherTheme::pulse_wave(tick_timer);
        let is_active_dl = in_progress_op.is_some();

        widget::container(
            row![clickable_body, right_col]
                .spacing(12)
                .align_y(Alignment::Start),
        )
        .padding(14)
        .width(Length::Fill)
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
                // Separate resolution chips (e.g. 16x, 32x, 64x, 128x...) from normal categories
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
                widget::text(err).size(12).style(tsubtitle),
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
                        widget::text(tr(lang, "All", "الكل"))
                            .size(10)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([2, 7])
                    .style(move |t: &LauncherTheme, s| t.style_button_pill(s, self.use_all))
                    .on_press(InstallModsMessage::CategoriesUseAll(true).into()),
                    widget::button(
                        widget::text(tr(lang, "Any", "أي"))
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

fn format_downloads(downloads: usize) -> String {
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
        let btn = widget::button(
            row![
                icon,
                widget::text(label)
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([7, 13])
        .style(move |t: &LauncherTheme, s| t.style_button_primary_pulse(s, phase));

        if can_cancel {
            btn.on_press(InstallModsMessage::Download(i).into()).into()
        } else {
            btn.into()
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
