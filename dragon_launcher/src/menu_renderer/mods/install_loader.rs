use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::Instance;
use ql_mod_manager::loaders::fabric::{self, FabricVersionList, FabricVersionListItem};

use crate::state::{InstallPaperMessage, MenuInstallPaper};
use crate::{
    icons,
    menu_renderer::{Element, back_button_lang, button_with_icon, tr},
    state::{
        InstallFabricMessage, InstallOptifineMessage, ManageModsMessage, MenuInstallFabric,
        MenuInstallForge, MenuInstallOptifine, Message,
    },
    stylesheet::styles::LauncherTheme,
};
use crate::{menu_renderer::Column, stylesheet::color::Color};

impl MenuInstallOptifine {
    pub fn view(&'_ self) -> Element<'_> {
        match self {
            MenuInstallOptifine::InstallingB173 { ui_lang } => column![
                widget::text(if ui_lang == "ar" {
                    "جارٍ تثبيت OptiFine للإصدار Beta 1.7.3...".to_string()
                } else {
                    "Installing OptiFine for Beta 1.7.3...".to_string()
                })
                .size(20)
                .shaping(widget::text::Shaping::Advanced)
            ]
            .padding(10),
            MenuInstallOptifine::Installing {
                ui_lang,
                optifine_install_progress,
                java_install_progress,
                is_java_being_installed,
                ..
            } => column![
                widget::text(tr(ui_lang, "Installing OptiFine", "جارٍ تثبيت OptiFine"))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                optifine_install_progress.view()
            ]
            .push_maybe(
                java_install_progress
                    .as_ref()
                    .filter(|_| *is_java_being_installed)
                    .map(|java| java.view()),
            )
            .padding(10)
            .spacing(10),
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
                } else {
                    menu
                }
            }
        }
        .into()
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
                let dots = ".".repeat((tick_timer % 3) + 1);
                let text = if ui_lang == "ar" {
                    format!("جارٍ تحميل قائمة إصدارات {loader_name}{dots}")
                } else {
                    format!("Loading {loader_name} version list{dots}")
                };

                column![
                    back_button_lang(ui_lang).on_press(ManageModsMessage::Open.into()),
                    widget::text(text)
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced)
                ]
            }
            MenuInstallFabric::Loaded {
                ui_lang,
                progress: Some(progress),
                backend,
                ..
            } => {
                column![
                    widget::text(if ui_lang == "ar" {
                        format!("جارٍ تثبيت {backend}...")
                    } else {
                        format!("Installing {backend}...")
                    })
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                    progress.view(),
                ]
            }
            MenuInstallFabric::Unsupported { ui_lang, is_quilt } => {
                let loader_name = if *is_quilt { "Quilt" } else { "Fabric" };
                column![
                    back_button_lang(ui_lang).on_press(ManageModsMessage::Open.into()),
                    widget::text(if ui_lang == "ar" {
                        format!("{loader_name} غير مدعوم لإصدار Minecraft هذا.")
                    } else {
                        format!("{loader_name} is unsupported for this Minecraft version.")
                    })
                    .shaping(widget::text::Shaping::Advanced)
                ]
            }
            MenuInstallFabric::Loaded {
                ui_lang,
                fabric_versions: FabricVersionList::Unsupported,
                backend,
                ..
            } => {
                column![
                    back_button_lang(ui_lang).on_press(ManageModsMessage::Open.into()),
                    widget::text(if ui_lang == "ar" {
                        format!("{backend} غير مدعوم لإصدار Minecraft هذا.")
                    } else {
                        format!("{backend} is unsupported for this Minecraft version.")
                    })
                    .shaping(widget::text::Shaping::Advanced)
                ]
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
        .padding(10)
        .spacing(10)
        .into()
    }
}

fn install_fabric_main<'a>(
    selected_instance: &Instance,
    backend: &'a fabric::BackendType,
    fabric_version: &'a str,
    fabric_versions: &'a FabricVersionList,
    lang: &str,
) -> widget::Column<'a, Message, LauncherTheme> {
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
                _ => unreachable!(),
            };

            column![
                widget::text(tr(
                    lang,
                    "Pick an implementation of Fabric for beta 1.7.3:",
                    "اختر تنفيذًا لـ Fabric للإصدار beta 1.7.3:"
                ))
                .shaping(widget::text::Shaping::Advanced),
                widget::pick_list(
                    [
                        fabric::BackendType::Babric,
                        fabric::BackendType::OrnitheMCFabric,
                        fabric::BackendType::CursedLegacy
                    ],
                    Some(backend),
                    |b| InstallFabricMessage::ChangeBackend(b).into()
                ),
                version_list(list, fabric_version, lang),
            ]
            .spacing(5)
        }
        FabricVersionList::Both {
            legacy_fabric,
            ornithe_mc,
        } => {
            let list = match backend {
                fabric::BackendType::LegacyFabric => legacy_fabric,
                fabric::BackendType::OrnitheMCFabric => ornithe_mc,
                _ => unreachable!(),
            };

            column![
                widget::text(tr(
                    lang,
                    "Pick an implementation of Fabric:",
                    "اختر تنفيذًا لـ Fabric:"
                ))
                .shaping(widget::text::Shaping::Advanced),
                widget::pick_list(
                    [
                        fabric::BackendType::LegacyFabric,
                        fabric::BackendType::OrnitheMCFabric,
                    ],
                    Some(backend),
                    |b| InstallFabricMessage::ChangeBackend(b).into()
                ),
                version_list(list, fabric_version, lang),
            ]
            .spacing(5)
        }

        FabricVersionList::Unsupported => unreachable!(),
    };

    column![
        back_button_lang(lang).on_press(ManageModsMessage::Open.into()),
        widget::text(if lang == "ar" {
            format!("تثبيت {backend} لـ «{}»", selected_instance.get_name())
        } else {
            format!("Install {backend} for \"{}\"", selected_instance.get_name())
        })
        .size(20)
        .shaping(widget::text::Shaping::Advanced),
        picker,
        button_with_icon(icons::download(), tr(lang, "Install", "تثبيت"), 16)
            .on_press(InstallFabricMessage::ButtonClicked.into()),
    ]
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
        widget::text(tr(lang, "Version:", "الإصدار:")).shaping(widget::text::Shaping::Advanced),
        row![widget::pick_list(list, Some(selected.clone()), |n| {
            InstallFabricMessage::VersionSelected(n.loader.version).into()
        })]
        .push_maybe(list.first().filter(|n| **n == selected).map(|_| tr(
            lang,
            "(latest, recommended)",
            "(الأحدث، موصى به)"
        )))
        .spacing(5)
        .align_y(Alignment::Center),
    ]
    .spacing(5)
}

impl MenuInstallForge {
    pub fn view(&'_ self) -> Element<'_> {
        let lang = &self.ui_lang;
        let main_block = column![
            widget::text(tr(
                lang,
                "Installing Forge/NeoForge...",
                "جارٍ تثبيت Forge/NeoForge..."
            ))
            .size(20)
            .shaping(widget::text::Shaping::Advanced),
            self.forge_progress.view()
        ]
        .spacing(10);

        if self.is_java_getting_installed && self.java_progress.num < 1.0 {
            column![
                main_block,
                widget::text(tr(lang, "Installing Java...", "جارٍ تثبيت Java..."))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                self.java_progress.view()
            ]
        } else {
            main_block
        }
        .padding(20)
        .spacing(10)
        .into()
    }
}

impl MenuInstallPaper {
    pub fn view(&'_ self, tick_timer: usize) -> Element<'_> {
        match self {
            MenuInstallPaper::Loading { ui_lang, .. } => {
                let dots = ".".repeat((tick_timer % 3) + 1);
                let text = if ui_lang == "ar" {
                    format!("جارٍ التحميل{dots}")
                } else {
                    format!("Loading{dots}")
                };
                column![
                    back_button_lang(ui_lang).on_press(ManageModsMessage::Open.into()),
                    widget::text(text)
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced),
                ]
            }
            .padding(10)
            .spacing(10)
            .into(),
            MenuInstallPaper::Loaded {
                ui_lang,
                version,
                versions,
            } => column![
                back_button_lang(ui_lang).on_press(ManageModsMessage::Open.into()),
                widget::text(tr(ui_lang, "Select Version", "اختر الإصدار"))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                row![widget::pick_list(versions.clone(), Some(version), |v| {
                    Message::InstallPaper(InstallPaperMessage::VersionSelected(v))
                })]
                .push_maybe(versions.first().is_some_and(|n| n == version).then_some(tr(
                    ui_lang,
                    "(latest, recommended)",
                    "(الأحدث، موصى به)"
                )),)
                .align_y(Alignment::Center),
                button_with_icon(icons::download(), tr(ui_lang, "Install", "تثبيت"), 16)
                    .on_press(Message::InstallPaper(InstallPaperMessage::ButtonClicked)),
            ]
            .padding(10)
            .spacing(10)
            .into(),
            MenuInstallPaper::Installing { ui_lang } => {
                let dots = ".".repeat((tick_timer % 3) + 1);
                let text = if ui_lang == "ar" {
                    format!("جارٍ تثبيت Paper{dots}")
                } else {
                    format!("Installing Paper{dots}")
                };
                column![
                    widget::text(text)
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .padding(10)
                .into()
            }
        }
    }
}
