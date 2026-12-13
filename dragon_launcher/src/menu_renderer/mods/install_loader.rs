use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::Instance;
use ql_mod_manager::loaders::fabric::{self, FabricVersionList, FabricVersionListItem};

use crate::state::{InstallPaperMessage, MenuInstallPaper};
use crate::{
    icons,
    menu_renderer::{Element, back_button_lang, button_with_icon, progress_card, tr, tsubtitle},
    state::{
        InstallFabricMessage, InstallOptifineMessage, ManageModsMessage, MenuInstallFabric,
        MenuInstallForge, MenuInstallOptifine, Message,
    },
    stylesheet::styles::LauncherTheme,
};
use crate::{menu_renderer::Column, stylesheet::color::Color};

impl MenuInstallOptifine {
    pub fn view(&'_ self, tick_timer: usize) -> Element<'_> {
        match self {
            MenuInstallOptifine::InstallingB173 { ui_lang } => progress_card(
                tr(
                    ui_lang,
                    "Installing OptiFine (Beta 1.7.3)",
                    "جارٍ تثبيت OptiFine لإصدار Beta 1.7.3",
                )
                .to_owned(),
                tr(
                    ui_lang,
                    "Patching the client jar...",
                    "جارٍ تعديل ملف اللعبة...",
                ),
                vec![(
                    String::new(),
                    widget::progress_bar(0.0..=1.0, LauncherTheme::pulse_wave(tick_timer))
                        .height(10)
                        .into(),
                )],
                tick_timer,
                Some(install_hint(ui_lang)),
            ),
            MenuInstallOptifine::Installing {
                ui_lang,
                optifine_install_progress,
                java_install_progress,
                is_java_being_installed,
                ..
            } => {
                let mut sections: Vec<(String, Element<'_>)> = vec![(
                    tr(ui_lang, "OptiFine Installer", "مثبّت OptiFine").to_owned(),
                    optifine_install_progress.view().into(),
                )];
                if let Some(java) = java_install_progress
                    .as_ref()
                    .filter(|_| *is_java_being_installed)
                {
                    sections.push((
                        tr(ui_lang, "Downloading Java", "تنزيل Java").to_owned(),
                        java.view().into(),
                    ));
                }
                progress_card(
                    tr(ui_lang, "Installing OptiFine", "جارٍ تثبيت OptiFine").to_owned(),
                    tr(
                        ui_lang,
                        "Extracting and configuring OptiFine for this instance...",
                        "جارٍ استخراج وإعداد OptiFine لهذه النسخة...",
                    ),
                    sections,
                    tick_timer,
                    Some(install_hint(ui_lang)),
                )
            }
            MenuInstallOptifine::Choosing {
                ui_lang,
                delete_installer,
                drag_and_drop_hovered,
                ..
            } => {
                let menu = self
                    .install_optifine_screen(*delete_installer, ui_lang)
                    .padding(10)
                    .spacing(10);
                if *drag_and_drop_hovered {
                    column![widget::stack!(
                        menu,
                        widget::center(widget::button(
                            widget::text(tr(
                                ui_lang,
                                "Drag and drop the OptiFine installer",
                                "اسحب مثبّت OptiFine وأفلته هنا"
                            ))
                            .size(20)
                            .shaping(widget::text::Shaping::Advanced)
                        ))
                    )]
                    .into()
                } else {
                    menu.into()
                }
            }
        }
    }

    fn install_optifine_screen<'a>(
        &self,
        delete_installer: bool,
        lang: &str,
    ) -> widget::Column<'a, Message, LauncherTheme, iced::Renderer> {
        column![
            row![
                back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
                widget::text(tr(lang, "Install OptiFine", "تثبيت OptiFine"))
                    .size(20)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            widget::container(
                column![
                    widget::text(tr(
                        lang,
                        "1. Open the OptiFine download page and download the installer.",
                        "1. افتح صفحة تنزيل OptiFine ونزّل المثبّت."
                    ))
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        lang,
                        "WARNING: Make sure to download the correct version. You may need to click 'Show all versions'",
                        "تحذير: تأكد من تنزيل الإصدار الصحيح. قد تحتاج إلى النقر على «إظهار كل الإصدارات»"
                    ))
                    .size(12)
                    .style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_amber()),
                    })
                    .shaping(widget::text::Shaping::Advanced),
                    widget::button(
                        widget::text(tr(lang, "Open download page", "فتح صفحة التنزيل"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([8, 16])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::CoreOpenLink(self.get_url().to_owned()))
                ]
                .spacing(10)
            )
            .padding(16)
            .width(Length::Fill)
            .style(LauncherTheme::style_card),
            widget::container(
                column![
                    widget::text(tr(lang, "2. Select the installer file", "2. اختر ملف المثبّت"))
                        .size(14)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::checkbox(
                        tr(lang, "Delete installer after use", "حذف المثبّت بعد الاستخدام"),
                        delete_installer
                    )
                    .text_shaping(widget::text::Shaping::Advanced)
                    .size(14)
                    .text_size(14)
                    .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
                    .on_toggle(|t| InstallOptifineMessage::DeleteInstallerToggle(t).into()),
                    widget::button(
                        widget::text(tr(lang, "Select File", "اختيار ملف"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([9, 18])
                    .style(LauncherTheme::style_button_primary)
                    .on_press(InstallOptifineMessage::SelectInstallerStart.into())
                ]
                .spacing(10)
            )
            .padding(16)
            .width(Length::Fill)
            .style(LauncherTheme::style_card_accent)
        ]
        .padding(14)
        .spacing(12)
        .width(Length::Fill)
        .height(Length::Fill)
    }
}

impl MenuInstallFabric {
    pub fn view(&'_ self, selected_instance: &Instance, tick_timer: usize) -> Element<'_> {
        match self {
            MenuInstallFabric::Loading {
                ui_lang, is_quilt, ..
            } => {
                let loader_name = if *is_quilt { "Quilt" } else { "Fabric" };
                let title = if ui_lang == "ar" {
                    format!("جارٍ تحميل إصدارات {loader_name}")
                } else {
                    format!("Loading {loader_name} versions")
                };
                loading_card(ui_lang, &title, tick_timer)
            }
            MenuInstallFabric::Loaded {
                ui_lang,
                progress: Some(progress),
                backend,
                ..
            } => {
                let title = if ui_lang == "ar" {
                    format!("جارٍ تثبيت {backend}")
                } else {
                    format!("Installing {backend}")
                };
                progress_card(
                    title,
                    tr(
                        ui_lang,
                        "Downloading loader libraries and setting up the instance...",
                        "جارٍ تنزيل مكتبات المحمّل وإعداد النسخة...",
                    ),
                    vec![(
                        tr(ui_lang, "Mod loader", "محمّل المودات").to_owned(),
                        progress.view().into(),
                    )],
                    tick_timer,
                    Some(install_hint(ui_lang)),
                )
            }
            MenuInstallFabric::Unsupported { ui_lang, is_quilt } => {
                let loader_name = if *is_quilt { "Quilt" } else { "Fabric" };
                let msg = if ui_lang == "ar" {
                    format!("{loader_name} غير مدعوم لإصدار Minecraft هذا.")
                } else {
                    format!("{loader_name} is unsupported for this Minecraft version.")
                };
                unsupported_card(ui_lang, msg)
            }
            MenuInstallFabric::Loaded {
                ui_lang,
                fabric_versions: FabricVersionList::Unsupported,
                backend,
                ..
            } => {
                let msg = if ui_lang == "ar" {
                    format!("{backend} غير مدعوم لإصدار Minecraft هذا.")
                } else {
                    format!("{backend} is unsupported for this Minecraft version.")
                };
                unsupported_card(ui_lang, msg)
            }
            MenuInstallFabric::Loaded {
                ui_lang,
                backend,
                fabric_version,
                fabric_versions,
                ..
            } => install_fabric_main(
                selected_instance,
                backend,
                fabric_version,
                fabric_versions,
                ui_lang,
            ),
        }
    }
}

fn unsupported_card(lang: &str, msg: String) -> Element<'static> {
    widget::container(
        widget::container(
            column![
                widget::text(msg)
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
            ]
            .spacing(16)
            .align_x(Alignment::Center),
        )
        .padding(24)
        .max_width(520)
        .style(|t: &LauncherTheme| {
            let mut s = t.style_card();
            s.background = Some(iced::Background::Color(t.get(Color::Dark)));
            s
        }),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(|t: &LauncherTheme| t.style_container_sharp_box(0.0, Color::ExtraDark))
    .into()
}

fn install_fabric_main<'a>(
    selected_instance: &Instance,
    backend: &'a fabric::BackendType,
    fabric_version: &'a str,
    fabric_versions: &'a FabricVersionList,
    lang: &str,
) -> Element<'a> {
    let picker = match fabric_versions {
        FabricVersionList::Quilt(l)
        | FabricVersionList::Fabric(l)
        | FabricVersionList::LegacyFabric(l)
        | FabricVersionList::OrnitheMCQuilt(l)
        | FabricVersionList::OrnitheMCFabric(l) => version_list(l, fabric_version, lang),

        FabricVersionList::Beta173 {
            ornithe_mc,
            babric,
            cursed_legacy,
        } => {
            let list = match backend {
                fabric::BackendType::OrnitheMCFabric => ornithe_mc,
                fabric::BackendType::Babric => babric,
                fabric::BackendType::CursedLegacy => cursed_legacy,
                _ => babric,
            };

            column![
                widget::text(tr(
                    lang,
                    "Pick an implementation of Fabric for beta 1.7.3:",
                    "اختر نوع محمّل Fabric لإصدار beta 1.7.3:"
                ))
                .size(13)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
                widget::pick_list(
                    [
                        fabric::BackendType::Babric,
                        fabric::BackendType::OrnitheMCFabric,
                        fabric::BackendType::CursedLegacy
                    ],
                    Some(backend),
                    |b| InstallFabricMessage::ChangeBackend(b).into()
                )
                .padding([8, 12]),
                version_list(list, fabric_version, lang),
            ]
            .spacing(8)
        }
        FabricVersionList::Both {
            legacy_fabric,
            ornithe_mc,
        } => {
            let list = match backend {
                fabric::BackendType::LegacyFabric => legacy_fabric,
                fabric::BackendType::OrnitheMCFabric => ornithe_mc,
                _ => legacy_fabric,
            };

            column![
                widget::text(tr(
                    lang,
                    "Pick an implementation of Fabric:",
                    "اختر نوع محمّل Fabric:"
                ))
                .size(13)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
                widget::pick_list(
                    [
                        fabric::BackendType::LegacyFabric,
                        fabric::BackendType::OrnitheMCFabric,
                    ],
                    Some(backend),
                    |b| InstallFabricMessage::ChangeBackend(b).into()
                )
                .padding([8, 12]),
                version_list(list, fabric_version, lang),
            ]
            .spacing(8)
        }

        FabricVersionList::Unsupported => column![
            widget::text(tr(
                lang,
                "This Minecraft version is not supported by Fabric.",
                "هذا الإصدار من ماين كرافت غير مدعوم بواسطة Fabric."
            ))
            .size(13)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ],
    };

    let title = if lang == "ar" {
        format!("تثبيت {backend} لـ «{}»", selected_instance.get_name())
    } else {
        format!("Install {backend} for \"{}\"", selected_instance.get_name())
    };
    chooser_card(
        lang,
        &title,
        tr(
            lang,
            "Lightweight, fast mod loader. The latest version is usually recommended.",
            "محمّل مودات خفيف وسريع. يُنصح عادةً باختيار أحدث إصدار.",
        ),
        picker.into(),
        InstallFabricMessage::ButtonClicked.into(),
    )
}

fn version_list<'a>(
    list: &'a [FabricVersionListItem],
    selected: &'a str,
    lang: &str,
) -> Column<'a> {
    let selected = FabricVersionListItem {
        loader: fabric::FabricVersion {
            version: selected.to_owned(),
        },
    };
    column![
        widget::text(tr(lang, "Version", "الإصدار"))
            .size(13)
            .style(|t: &LauncherTheme| t.style_text(Color::White))
            .shaping(widget::text::Shaping::Advanced),
        row![
            widget::pick_list(list, Some(selected.clone()), |n| {
                InstallFabricMessage::VersionSelected(n.loader.version).into()
            })
            .padding([8, 12])
        ]
        .push_maybe(
            list.first()
                .filter(|n| **n == selected)
                .map(|_| latest_badge(lang))
        )
        .spacing(10)
        .align_y(Alignment::Center),
    ]
    .spacing(8)
}

impl MenuInstallForge {
    pub fn view(&'_ self, tick_timer: usize) -> Element<'_> {
        let lang = &self.ui_lang;
        let mut sections: Vec<(String, Element<'_>)> = vec![(
            tr(lang, "Mod loader", "محمّل المودات").to_owned(),
            self.forge_progress.view().into(),
        )];
        if self.is_java_getting_installed && self.java_progress.num < 1.0 {
            sections.push((
                tr(lang, "Downloading the required Java", "تنزيل Java المطلوبة").to_owned(),
                self.java_progress.view().into(),
            ));
        }
        progress_card(
            tr(lang, "Installing Forge / NeoForge", "جارٍ تثبيت Forge / NeoForge").to_owned(),
            tr(
                lang,
                "The official installer runs in the background. This can take a few minutes the first time.",
                "يعمل المثبّت الرسمي في الخلفية. قد يستغرق ذلك بضع دقائق في المرة الأولى.",
            ),
            sections,
            tick_timer,
            Some(install_hint(lang)),
        )
    }
}

fn install_hint(lang: &str) -> Element<'static> {
    widget::container(
        widget::text(tr(
            lang,
            "Tip: keep the launcher open until installation finishes. Your game files are not touched until it succeeds.",
            "نصيحة: أبقِ اللانشر مفتوحًا حتى ينتهي التثبيت. لن تُعدَّل ملفات اللعبة حتى ينجح التثبيت.",
        ))
        .size(11)
        .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
        .shaping(widget::text::Shaping::Advanced),
    )
    .padding([8, 12])
    .width(Length::Fill)
    .style(LauncherTheme::style_card_inner)
    .into()
}

impl MenuInstallPaper {
    pub fn view(&'_ self, tick_timer: usize) -> Element<'_> {
        match self {
            MenuInstallPaper::Loading { ui_lang, .. } => loading_card(
                ui_lang,
                tr(ui_lang, "Loading Paper versions", "جارٍ تحميل إصدارات Paper"),
                tick_timer,
            ),
            MenuInstallPaper::Loaded {
                ui_lang,
                version,
                versions,
            } => {
                let is_latest = versions.first().is_some_and(|n| n == version);
                chooser_card(
                    ui_lang,
                    tr(ui_lang, "Install Paper", "تثبيت Paper"),
                    tr(
                        ui_lang,
                        "High-performance server software compatible with Bukkit/Spigot plugins.",
                        "برنامج سيرفر عالي الأداء ومتوافق مع إضافات Bukkit/Spigot.",
                    ),
                    column![
                        widget::text(tr(ui_lang, "Version", "الإصدار"))
                            .size(13)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                        row![
                            widget::pick_list(versions.clone(), Some(version), |v| {
                                Message::InstallPaper(InstallPaperMessage::VersionSelected(v))
                            })
                            .padding([8, 12])
                        ]
                        .push_maybe(is_latest.then(|| latest_badge(ui_lang)))
                        .spacing(10)
                        .align_y(Alignment::Center),
                    ]
                    .spacing(8)
                    .into(),
                    Message::InstallPaper(InstallPaperMessage::ButtonClicked),
                )
            }
            MenuInstallPaper::Installing { ui_lang } => progress_card(
                tr(ui_lang, "Installing Paper", "جارٍ تثبيت Paper").to_owned(),
                tr(
                    ui_lang,
                    "Downloading the server jar...",
                    "جارٍ تنزيل ملف السيرفر...",
                ),
                vec![(
                    String::new(),
                    widget::progress_bar(0.0..=1.0, LauncherTheme::pulse_wave(tick_timer))
                        .height(10)
                        .into(),
                )],
                tick_timer,
                None,
            ),
        }
    }
}

fn latest_badge(lang: &str) -> Element<'static> {
    widget::container(
        widget::text(tr(lang, "Latest · Recommended", "الأحدث · موصى به"))
            .size(11)
            .shaping(widget::text::Shaping::Advanced),
    )
    .padding([3, 9])
    .style(LauncherTheme::style_badge_green)
    .into()
}

fn loading_card<'a>(lang: &str, title: &str, tick_timer: usize) -> Element<'a> {
    progress_card(
        title.to_owned(),
        tr(lang, "Fetching the version list...", "جارٍ جلب قائمة الإصدارات..."),
        vec![(
            String::new(),
            widget::progress_bar(0.0..=1.0, LauncherTheme::pulse_wave(tick_timer))
                .height(10)
                .into(),
        )],
        tick_timer,
        Some(
            back_button_lang(lang)
                .on_press(ManageModsMessage::Open.into())
                .into(),
        ),
    )
}

/// Glass "pick a version and install" card shared by Fabric/Quilt/Paper.
fn chooser_card<'a>(
    lang: &str,
    title: &str,
    subtitle: &str,
    picker: Element<'a>,
    install: Message,
) -> Element<'a> {
    let title = title.to_owned();
    let subtitle = subtitle.to_owned();
    column![
        row![
            back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
            widget::text(title)
                .size(20)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        widget::container(
            column![
                widget::text(subtitle)
                    .size(12)
                    .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                    .shaping(widget::text::Shaping::Advanced),
                picker,
                button_with_icon(icons::download_s(14), tr(lang, "Install", "تثبيت"), 14)
                    .padding([9, 22])
                    .style(LauncherTheme::style_button_primary)
                    .on_press(install),
            ]
            .spacing(14),
        )
        .padding(18)
        .width(Length::Fill)
        .style(LauncherTheme::style_card_accent),
    ]
    .padding(16)
    .spacing(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
