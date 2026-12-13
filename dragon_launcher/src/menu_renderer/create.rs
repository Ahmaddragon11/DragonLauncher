use std::collections::HashSet;

use iced::{
    Alignment, Length,
    widget::{self, column, row, tooltip::Position},
};
use ql_core::{InstanceKind, ListEntryKind};

use crate::{
    cli::{EXPERIMENTAL_MMC_IMPORT, EXPERIMENTAL_SERVERS},
    icons,
    menu_renderer::{
        Column, Element, back_to_launch_screen, button_with_icon, dots, launch::import_description,
        progress_card, shortcut_ctrl, sidebar_button, tooltip, tr, tsubtitle,
    },
    state::{CreateInstanceMessage, MenuCreateInstance, MenuCreateInstanceChoosing, Message},
    stylesheet::{color::Color, styles::LauncherTheme},
};

impl MenuCreateInstance {
    pub fn view(
        &self,
        existing_instances: Option<&[String]>,
        timer: usize,
        lang: &str,
    ) -> Element<'_> {
        match self {
            MenuCreateInstance::Choosing(menu) => menu.view(existing_instances, timer).into(),
            MenuCreateInstance::DownloadingInstance(progress, kind) => {
                let title = format!(
                    "{} {}",
                    tr(lang, "Downloading", "جارٍ تنزيل"),
                    match kind {
                        InstanceKind::Server => tr(lang, "Server", "السيرفر"),
                        InstanceKind::Client => tr(lang, "Instance", "النسخة"),
                    }
                );
                progress_card(
                    title,
                    tr(
                        lang,
                        "Downloading game libraries, version manifest, and assets...",
                        "جارٍ تنزيل مكتبات اللعبة وملفات الإصدار والموارد...",
                    ),
                    vec![(
                        tr(lang, "Download progress", "تقدم التنزيل").to_owned(),
                        progress.view().into(),
                    )],
                    timer,
                    None,
                )
            }
            MenuCreateInstance::ImportingInstance(progress) => progress_card(
                tr(lang, "Importing Instance", "جارٍ استيراد النسخة").to_owned(),
                tr(
                    lang,
                    "Extracting files and preparing the imported instance...",
                    "جارٍ استخراج الملفات وإعداد النسخة المستوردة...",
                ),
                vec![(
                    tr(lang, "Import progress", "تقدم الاستيراد").to_owned(),
                    progress.view().into(),
                )],
                timer,
                None,
            ),
        }
    }
}

impl MenuCreateInstanceChoosing {
    fn view(
        &self,
        existing_instances: Option<&[String]>,
        timer: usize,
    ) -> widget::PaneGrid<'_, Message, LauncherTheme> {
        widget::pane_grid(&self.sidebar_grid_state, |_, is_sidebar, _| {
            if *is_sidebar {
                self.get_sidebar_contents(timer).into()
            } else {
                self.get_main_page(existing_instances).into()
            }
        })
        .on_resize(10, |t| CreateInstanceMessage::SidebarResize(t.ratio).into())
    }

    fn get_sidebar_contents(&self, timer: usize) -> widget::Container<'_, Message, LauncherTheme> {
        fn side_box<'a>(
            e: impl Into<Element<'a>>,
        ) -> widget::Container<'a, Message, LauncherTheme> {
            widget::container(e)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark))
        }

        let header = self.get_sidebar_header();

        let versions = match &self.list {
            Ok(Some(v)) => v,
            Ok(None) => {
                return side_box(
                    column![
                        header,
                        widget::text(format!(
                            "{}{}",
                            tr(&self.ui_lang, "Loading versions", "جارٍ تحميل الإصدارات"),
                            dots(timer)
                        ))
                        .style(tsubtitle)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                    ]
                    .spacing(10)
                    .padding(10),
                );
            }
            Err(err) => {
                return side_box(
                    column![
                        header,
                        widget::text(format!(
                            "{}\n\n{err}",
                            tr(
                                &self.ui_lang,
                                "Failed to load versions:",
                                "فشل تحميل الإصدارات:"
                            )
                        ))
                        .style(tsubtitle)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                    ]
                    .spacing(10)
                    .padding(10),
                );
            }
        };

        let query_lower = self.search_box.trim().to_lowercase();
        let versions_iter = versions
            .iter()
            .filter(|n| n.supports_server || !matches!(self.kind, InstanceKind::Server))
            .filter(|n| self.selected_categories.contains(&n.kind))
            .filter(|n| query_lower.is_empty() || n.name.to_lowercase().contains(&query_lower));

        side_box(
            column![
                column![header].padding(10),
                widget::scrollable(widget::column(versions_iter.map(|n| {
                    let label = widget::text(&n.name).size(14).style(|t: &LauncherTheme| {
                        t.style_text(if n.kind == ListEntryKind::Snapshot {
                            Color::Mid
                        } else {
                            Color::Light
                        })
                    });

                    sidebar_button(
                        n,
                        &self.selected_version,
                        label,
                        CreateInstanceMessage::VersionSelected(n.clone()).into(),
                    )
                    .into()
                })))
                .spacing(0)
                .style(LauncherTheme::style_scrollable_flat_extra_dark)
                .height(Length::Fill)
                .id(widget::scrollable::Id::new("MenuCreateInstance:sidebar"))
            ]
            .padding(iced::Padding::new(0.0).right(5.0)),
        )
    }

    fn get_sidebar_header(&self) -> Column<'_> {
        let pb = [6, 12];

        let back_button =
            button_with_icon(icons::back_s(12), tr(&self.ui_lang, "Back", "رجوع"), 13)
                .padding(pb)
                .style(LauncherTheme::style_button_glass)
                .on_press(back_to_launch_screen(None));

        let refresh_button = tooltip(
            widget::button(icons::refresh_s(13))
                .padding([7, 10])
                .style(LauncherTheme::style_button_glass)
                .on_press(CreateInstanceMessage::RefreshVersions.into()),
            widget::text(tr(
                &self.ui_lang,
                "Refresh latest Minecraft versions",
                "تحديث أحدث إصدارات ماين كرافت",
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
            Position::Bottom,
        );

        let enabled_servers = EXPERIMENTAL_SERVERS.read().is_ok_and(|n| *n);

        column![
            row![back_button, widget::horizontal_space(), refresh_button]
                .spacing(8)
                .align_y(Alignment::Center),
            widget::text_input(
                tr(
                    &self.ui_lang,
                    "Search versions (e.g. 1.21)...",
                    "ابحث في الإصدارات (مثال: 1.21)..."
                ),
                &self.search_box,
            )
            .size(14)
            .padding([8, 12])
            .on_input(|t| CreateInstanceMessage::SearchInput(t).into())
            .on_submit(CreateInstanceMessage::SearchSubmit.into()),
        ]
        .push_maybe(
            (!self.search_box.trim().is_empty()).then_some(
                widget::text(tr(&self.ui_lang, "Search Results:", "نتائج البحث:"))
                    .style(tsubtitle)
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            ),
        )
        .push_maybe(enabled_servers.then(|| {
            let radio = |l, v| {
                widget::radio(l, v, Some(self.kind), |t| {
                    CreateInstanceMessage::ChangeKind(t).into()
                })
                .spacing(4)
                .size(12)
                .text_size(12)
                .text_shaping(widget::text::Shaping::Advanced)
            };
            row![
                widget::text(tr(&self.ui_lang, "Create:", "إنشاء:"))
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
                radio(tr(&self.ui_lang, "Instance", "نسخة"), InstanceKind::Client,),
                radio(tr(&self.ui_lang, "Server", "سيرفر"), InstanceKind::Server)
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .wrap()
        }))
        .spacing(8)
    }

    fn get_main_page(&self, existing_instances: Option<&[String]>) -> Element<'_> {
        let is_loading_version = self.selected_version.name.trim().is_empty();
        let effective_name = if self.instance_name.trim().is_empty() {
            match self.kind {
                InstanceKind::Server => format!("{} server", self.selected_version.name),
                InstanceKind::Client => self.selected_version.name.clone(),
            }
        } else {
            ql_core::sanitize_instance_name(self.instance_name.clone())
        };
        let create_block = if is_loading_version {
            CreateBlockReason::LoadingVersion
        } else if effective_name.is_empty() {
            CreateBlockReason::InvalidName
        } else if existing_instances.is_some_and(|n| n.iter().any(|x| x == &effective_name)) {
            CreateBlockReason::AlreadyExists
        } else {
            CreateBlockReason::Ready
        };

        let mmc_import = EXPERIMENTAL_MMC_IMPORT.read().is_ok_and(|n| *n);

        let selected_badge = widget::container(
            widget::text(format!(
                "{}: {}",
                tr(&self.ui_lang, "Version", "الإصدار"),
                if is_loading_version {
                    tr(&self.ui_lang, "Loading...", "جارٍ التحميل...")
                } else {
                    &self.selected_version.name
                }
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
        )
        .padding([5, 11])
        .style(LauncherTheme::style_badge);

        let name_input = match self.kind {
            InstanceKind::Server => widget::text_input(
                &format!("{} server", self.selected_version.name),
                &self.instance_name,
            ),
            InstanceKind::Client => {
                widget::text_input(&self.selected_version.name, &self.instance_name)
            }
        }
        .padding([8, 12])
        .on_input(|n| CreateInstanceMessage::NameInput(n).into())
        .on_submit_maybe(
            (create_block == CreateBlockReason::Ready).then_some(CreateInstanceMessage::Start.into()),
        );

        let form_card = widget::container(
            column![
                row![
                    widget::text(format!(
                        "{} {}",
                        tr(&self.ui_lang, "Create", "إنشاء"),
                        match self.kind {
                            InstanceKind::Client => tr(&self.ui_lang, "Instance", "نسخة"),
                            InstanceKind::Server => tr(&self.ui_lang, "Server", "سيرفر"),
                        }
                    ))
                    .size(24)
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
                    selected_badge,
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .push_maybe(mmc_import.then_some(tooltip(
                    widget::button(import_description(&self.ui_lang))
                        .padding([6, 12])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(CreateInstanceMessage::Import.into()),
                    widget::text(tr(
                        &self.ui_lang,
                        "Import Instance... (VERY EXPERIMENTAL right now)",
                        "استيراد نسخة... (تجريبي جدًا الآن)",
                    ))
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced),
                    Position::Top
                ))),
                widget::text(tr(
                    &self.ui_lang,
                    "Pick a version from the sidebar, give it a name, then hit Create.",
                    "اختر إصدارًا من الشريط الجانبي، واكتب اسمًا للنسخة، ثم اضغط «إنشاء».",
                ))
                .size(13)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                row![
                    widget::text(match self.kind {
                        InstanceKind::Client => {
                            tr(&self.ui_lang, "Instance name:", "اسم النسخة:")
                        }
                        InstanceKind::Server => {
                            tr(&self.ui_lang, "Server name:", "اسم السيرفر:")
                        }
                    })
                    .size(16)
                    .shaping(widget::text::Shaping::Advanced),
                    name_input,
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            ]
            .push_maybe(matches!(self.kind, InstanceKind::Client).then(|| {
                tooltip(
                    row![
                        widget::Space::with_width(2),
                        widget::checkbox(
                            tr(&self.ui_lang, "Download assets?", "تنزيل موارد اللعبة (الأصوات)؟"),
                            self.download_assets,
                        )
                        .text_size(14)
                        .size(15)
                        .text_shaping(widget::text::Shaping::Advanced)
                        .on_toggle(|t| {
                            Message::CreateInstance(CreateInstanceMessage::ChangeAssetToggle(t))
                        })
                    ],
                    widget::text(tr(
                        &self.ui_lang,
                        "If disabled, creating instance will be MUCH faster\nbut no sound or music will play",
                        "عند تعطيله، يكون إنشاء النسخة أسرع بكثير\nلكن بدون أصوات أو موسيقى داخل اللعبة",
                    ))
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
                    Position::FollowCursor,
                )
            }))
            .push(
                widget::text(tr(
                    &self.ui_lang,
                    "To sideload your own custom JARs, create an instance with a similar version, then go to \"Edit->Custom Jar File\"",
                    "لإضافة ملفات JAR مخصّصة، أنشئ نسخة بإصدار مشابه ثم انتقل إلى «تعديل ← ملف JAR مخصص»",
                ))
                .size(12)
                .style(|t: &LauncherTheme| t.style_text(Color::Mid))
                .shaping(widget::text::Shaping::Advanced),
            )
            .push_maybe({
                let real_platform = if cfg!(target_arch = "x86") {
                    "x86_64"
                } else {
                    "aarch64"
                };
                cfg!(target_pointer_width = "32").then_some(column![
                    // WARN: 32-bit
                    widget::text(tr(
                        &self.ui_lang,
                        "Minecraft 1.20.5 and above dropped support for 32-bit systems.",
                        "أوقفت ماين كرافت 1.20.5 والإصدارات الأحدث دعم أنظمة 32-بت.",
                    ))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text(format!(
                        "{} ({real_platform})",
                        tr(
                            &self.ui_lang,
                            "If your computer isn't outdated, you might have wanted to download DragonLauncher 64 bit",
                            "إن لم يكن جهازك قديمًا، ربما أردت تنزيل DragonLauncher بنسخة 64-بت",
                        )
                    ))
                    .shaping(widget::text::Shaping::Advanced),
                ])
            })
            .push(widget::vertical_space())
            .push(row![
                widget::horizontal_space(),
                get_create_button(create_block, &self.ui_lang),
            ])
            .spacing(14),
        )
        .padding(20)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(LauncherTheme::style_card_accent);

        let filters_card = widget::container(Self::get_version_filters(
            &self.ui_lang,
            &self.selected_categories,
        ))
        .padding(14)
        .width(Length::Fill)
        .style(LauncherTheme::style_card);

        widget::container(column![form_card, filters_card].spacing(12))
            .padding(14)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|t: &LauncherTheme| t.style_container_bg(0.0, None))
            .into()
    }

    fn get_version_filters(
        lang: &str,
        selected_categories: &HashSet<ListEntryKind>,
    ) -> Column<'static> {
        let list = widget::row(ListEntryKind::ALL.iter().map(|kind| {
            let is_checked = selected_categories.contains(kind);
            let mut label = match kind {
                ListEntryKind::Release => tr(lang, "Release", "إصدار").to_owned(),
                ListEntryKind::Snapshot => tr(lang, "Snapshot", "تجريبي (Snapshot)").to_owned(),
                ListEntryKind::Preclassic => tr(lang, "Pre-classic", "قبل الكلاسيك").to_owned(),
                ListEntryKind::Classic => tr(lang, "Classic", "كلاسيك").to_owned(),
                ListEntryKind::Indev => "Indev".to_owned(),
                ListEntryKind::Infdev => "Infdev".to_owned(),
                ListEntryKind::Alpha => "Alpha".to_owned(),
                ListEntryKind::Beta => "Beta".to_owned(),
                ListEntryKind::AprilFools => tr(lang, "April Fools", "كذبة أبريل").to_owned(),
                ListEntryKind::Special => tr(lang, "Special", "خاص").to_owned(),
            };
            label.push(' ');
            widget::checkbox(label, is_checked)
                .text_size(12)
                .size(13)
                .spacing(5)
                .text_shaping(widget::text::Shaping::Advanced)
                .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
                .on_toggle(move |_| CreateInstanceMessage::CategoryToggle(*kind).into())
                .into()
        }))
        .spacing(8)
        .wrap();

        let some_versions_are_hidden = (selected_categories.len() != ListEntryKind::ALL.len())
            .then_some(
                widget::text(format!(
                    "{} {}",
                    tr(lang, "Some versions are hidden", "بعض الإصدارات مخفية"),
                    if selected_categories.contains(&ListEntryKind::Release) {
                        ""
                    } else {
                        "(!)"
                    }
                ))
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            );

        column![
            row![
                widget::text(tr(lang, "Version Types", "أنواع الإصدارات"))
                    .size(14)
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .push_maybe(some_versions_are_hidden),
            list,
            widget::text(tr(
                lang,
                "Untick a type to hide those versions from the sidebar.",
                "ألغِ تحديد نوع لإخفاء إصداراته من الشريط الجانبي.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(6)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CreateBlockReason {
    Ready,
    LoadingVersion,
    InvalidName,
    AlreadyExists,
}

fn get_create_button(
    reason: CreateBlockReason,
    lang: &str,
) -> widget::Tooltip<'static, Message, LauncherTheme> {
    let create_button = button_with_icon(icons::new(), tr(lang, "Create", "إنشاء"), 15)
        .padding([10, 22])
        .style(LauncherTheme::style_button_primary)
        .on_press_maybe((reason == CreateBlockReason::Ready).then_some(CreateInstanceMessage::Start.into()));

    match reason {
        CreateBlockReason::Ready => tooltip(create_button, shortcut_ctrl("Enter"), Position::Bottom),
        CreateBlockReason::LoadingVersion => tooltip(
            create_button,
            widget::text(tr(
                lang,
                "Waiting for Minecraft versions to load...",
                "بانتظار تحميل قائمة إصدارات ماين كرافت...",
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
            Position::FollowCursor,
        ),
        CreateBlockReason::InvalidName => tooltip(
            create_button,
            widget::text(tr(
                lang,
                "Invalid instance name — please choose another name.",
                "اسم النسخة غير صالح — يرجى اختيار اسم آخر.",
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
            Position::FollowCursor,
        ),
        CreateBlockReason::AlreadyExists => tooltip(
            create_button,
            widget::text(tr(
                lang,
                "An instance with that name already exists!",
                "توجد نسخة بهذا الاسم مسبقًا!",
            ))
            .size(12)
            .shaping(widget::text::Shaping::Advanced),
            Position::FollowCursor,
        ),
    }
}
