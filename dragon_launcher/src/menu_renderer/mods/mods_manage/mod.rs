use crate::{
    icons,
    menu_renderer::{
        CTXI_SIZE, Column, Element, back_to_launch_screen, barthin, button_with_icon, ctx_button,
        ctx_button_empty, ctx_button_icon, dots, offsetbox, onboarding::IMG_LOGO, progress_card,
        subbutton_with_icon, tr, tsubtitle, view_info_message_lang,
    },
    message_handler::ForgeKind,
    state::{
        EditPresetsMessage, ExportModsTextMessage, ImageState, InstallFabricMessage,
        InstallModsMessage, InstallOptifineMessage, InstallPaperMessage, ManageJarModsMessage,
        ManageModsMessage, MenuEditMods, MenuEditModsModal, Message, ModDescriptionMessage,
        SelectedState,
    },
    stylesheet::{color::Color, styles::LauncherTheme},
};
use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::{Instance, InstanceKind, Loader, json::InstanceConfigJson};
use ql_mod_manager::store::QueryType;

pub const MODS_SIDEBAR_WIDTH: u16 = 238;

mod entry;

impl MenuEditMods {
    pub fn view<'a>(
        &'a self,
        selected_instance: &'a Instance,
        tick_timer: usize,
        images: &'a ImageState,
        window_size: (f32, f32),
    ) -> Element<'a> {
        if let Some(progress) = &self.updates.progress {
            return progress_card(
                tr(&self.ui_lang, "Updating Mods", "جارٍ تحديث المودات").to_owned(),
                tr(
                    &self.ui_lang,
                    "Downloading the latest compatible versions for this instance...",
                    "جارٍ تنزيل أحدث الإصدارات المتوافقة لهذه النسخة...",
                ),
                vec![(
                    tr(&self.ui_lang, "Update progress", "تقدم التحديث").to_owned(),
                    progress.view().into(),
                )],
                tick_timer,
                None,
            );
        }

        let menu_main = widget::Column::new()
            .push_maybe(self.ui_state.info_message.as_ref().map(|n| {
                view_info_message_lang(n, ManageModsMessage::SetInfoMessage(None).into(), &self.ui_lang)
            }))
            .push(if self.ui_lang == "ar" {
                row![
                    self.get_mod_list(images),
                    self.get_sidebar(selected_instance, tick_timer),
                ]
            } else {
                row![
                    self.get_sidebar(selected_instance, tick_timer),
                    self.get_mod_list(images),
                ]
            });

        self.render_overlays(selected_instance, window_size, menu_main)
    }

    fn render_overlays<'a>(
        &'a self,
        selected_instance: &'a Instance,
        window_size: (f32, f32),
        menu_main: widget::Column<'a, Message, LauncherTheme>,
    ) -> Element<'a> {
        let (window_width, window_height) = window_size;
        let is_rtl = self.ui_lang == "ar";

        if self.ui_state.drag_and_drop_hovered {
            return widget::stack!(
                menu_main,
                widget::center(
                    widget::container(
                        widget::text(tr(
                            &self.ui_lang,
                            "Drag and drop mod files to add them",
                            "اسحب ملفات المودات وأفلتها هنا لإضافتها",
                        ))
                        .size(20)
                        .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding(24)
                    .style(LauncherTheme::style_card_accent)
                )
            )
            .into();
        }

        match &self.ui_state.modal {
            Some(MenuEditModsModal::Submenu) => {
                let submenu = column![
                    ctx_button_icon(
                        icons::file_info_s(CTXI_SIZE),
                        tr(&self.ui_lang, "Export list as text", "تصدير القائمة كنص"),
                    )
                    .on_press(ExportModsTextMessage::Open.into()),
                    ctx_button_icon(
                        icons::download_s(CTXI_SIZE),
                        tr(
                            &self.ui_lang,
                            "See recommended mods",
                            "عرض المودات الموصى بها"
                        ),
                    )
                    .on_press(Message::RecommendedMods(
                        crate::state::RecommendedModMessage::Open
                    )),
                ]
                .spacing(4);

                let x = if is_rtl {
                    26.0
                } else {
                    f32::from(MODS_SIDEBAR_WIDTH) + 26.0
                };
                offsetbox(menu_main, submenu, x, 46, 200).into()
            }
            Some(MenuEditModsModal::RightClick(id, (x, y))) => offsetbox(
                menu_main,
                column![
                    ctx_button_icon(
                        icons::toggleon_s(CTXI_SIZE),
                        tr(&self.ui_lang, "Toggle", "تبديل"),
                    )
                    .on_press_maybe(
                        self.file_data
                            .mod_index
                            .mods
                            .get(id)
                            .is_some_and(|n| n.project_type == QueryType::Mods)
                            .then_some(ManageModsMessage::ToggleSelected.into())
                    ),
                    ctx_button_icon(icons::bin_s(CTXI_SIZE), tr(&self.ui_lang, "Delete", "حذف"))
                        .on_press(ManageModsMessage::DeleteSelected.into()),
                    ctx_button_icon(
                        icons::file_info_s(CTXI_SIZE),
                        tr(&self.ui_lang, "Mod Details", "تفاصيل المود"),
                    )
                    .on_press_with(|| ModDescriptionMessage::Open(id.clone()).into()),
                    ctx_button_empty(tr(&self.ui_lang, "Copy ID", "نسخ المعرف"))
                        .on_press_with(|| Message::CoreCopyText(id.get_internal_id().to_string())),
                ]
                .spacing(2),
                x.clamp(8.0, (window_width - 172.0).max(8.0)),
                y.clamp(8.0, (window_height - 140.0).max(8.0)),
                160,
            )
            .into(),
            Some(MenuEditModsModal::FolderMenu) => {
                let folder_menu = column![
                    ctx_button(tr(&self.ui_lang, "Mods Folder", "مجلد المودات")).on_press_with(
                        || {
                            Message::CoreOpenPath(
                                selected_instance.get_dot_minecraft_path().join("mods"),
                            )
                        }
                    ),
                    ctx_button(tr(
                        &self.ui_lang,
                        "Resource Packs Folder",
                        "مجلد حزم الموارد",
                    ))
                    .on_press_with(|| {
                        Message::CoreOpenPath(selected_instance.get_dot_minecraft_path().join(
                            if self.file_data.details.is_legacy_texturepacks() {
                                "texturepacks"
                            } else {
                                "resourcepacks"
                            },
                        ))
                    }),
                    ctx_button(tr(&self.ui_lang, "Shaders Folder", "مجلد الشيدرز")).on_press_with(
                        || {
                            Message::CoreOpenPath(
                                selected_instance
                                    .get_dot_minecraft_path()
                                    .join("shaderpacks"),
                            )
                        },
                    ),
                    ctx_button(tr(&self.ui_lang, "Datapacks Folder", "مجلد الداتاباك"))
                        .on_press_with(|| {
                            Message::CoreOpenPath(
                                selected_instance.get_dot_minecraft_path().join("datapacks"),
                            )
                        }),
                ]
                .spacing(4);

                let x = if is_rtl {
                    (window_width - f32::from(MODS_SIDEBAR_WIDTH) + 12.0).max(8.0)
                } else {
                    84.0
                };
                offsetbox(menu_main, folder_menu, x, 44, 188).into()
            }
            Some(MenuEditModsModal::AddFile) => {
                let addfile_msg = |q| Message::ManageMods(ManageModsMessage::AddFile(false, q));

                let menu = column![
                    ctx_button_icon(
                        icons::file_jar_s(CTXI_SIZE),
                        tr(&self.ui_lang, "Mod", "مود"),
                    )
                    .on_press(addfile_msg(QueryType::Mods)),
                    ctx_button_empty(tr(&self.ui_lang, "Shader Pack", "حزمة شيدر"))
                        .on_press(addfile_msg(QueryType::Shaders)),
                    ctx_button_empty(tr(&self.ui_lang, "Resource Pack", "حزمة موارد"))
                        .on_press(addfile_msg(QueryType::ResourcePacks)),
                    // HOOK: Datapack
                    // ctx_button_empty("Datapack").on_press(addfile_msg(QueryType::DataPacks)),
                    ctx_button_empty(tr(&self.ui_lang, "Modpack/QMP", "حزمة مودات/QMP"))
                        .on_press(addfile_msg(QueryType::ModPacks)),
                ]
                .spacing(4);

                let x = if is_rtl {
                    (window_width - f32::from(MODS_SIDEBAR_WIDTH) + 12.0).max(8.0)
                } else {
                    30.0
                };
                offsetbox(menu_main, menu, x, 76, 165).into()
            }
            None => menu_main.into(),
        }
    }

    fn get_sidebar<'a>(
        &'a self,
        selected_instance: &'a Instance,
        tick_timer: usize,
    ) -> widget::Scrollable<'a, Message, LauncherTheme> {
        const TOP_PADDING: iced::Padding = iced::Padding {
            top: 5.0,
            right: 8.0,
            bottom: 5.0,
            left: 8.0,
        };

        let open_folders_btn = button_with_icon(
            icons::folder_s(13),
            tr(&self.ui_lang, "Open...", "فتح..."),
            13,
        )
        .padding(TOP_PADDING)
        .style(LauncherTheme::style_button_glass)
        .on_press(
            ManageModsMessage::SetModal(
                if let Some(MenuEditModsModal::FolderMenu) = self.ui_state.modal {
                    None
                } else {
                    Some(MenuEditModsModal::FolderMenu)
                },
            )
            .into(),
        );

        let add_file_btn = button_with_icon(
            icons::file_s(13),
            tr(&self.ui_lang, "Add File...", "إضافة ملف..."),
            13,
        )
        .padding(TOP_PADDING)
        .width(Length::Fill)
        .style(LauncherTheme::style_button_glass)
        .on_press(
            ManageModsMessage::SetModal(
                if let Some(MenuEditModsModal::AddFile) = self.ui_state.modal {
                    None
                } else {
                    Some(MenuEditModsModal::AddFile)
                },
            )
            .into(),
        );

        widget::scrollable(
            column![
                column![
                    row![
                        button_with_icon(icons::back_s(13), tr(&self.ui_lang, "Back", "رجوع"), 13)
                            .padding(TOP_PADDING)
                            .style(LauncherTheme::style_button_glass)
                            .on_press(back_to_launch_screen(None)),
                        open_folders_btn,
                    ]
                    .spacing(6),
                    add_file_btn,
                ]
                .spacing(6),
                self.get_mod_installer_buttons(selected_instance.kind),
                widget::text(tr(&self.ui_lang, "Content", "المحتوى"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    &self.ui_lang,
                    "Download more content or manage patches.",
                    "نزّل محتوى إضافيًا أو أدِر الباتشات.",
                ))
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                column![
                    button_with_icon(
                        icons::download_s(14),
                        tr(&self.ui_lang, "Download Content...", "تنزيل محتوى..."),
                        13,
                    )
                    .padding([9, 12])
                    .width(Length::Fill)
                    .style(LauncherTheme::style_button_primary)
                    .on_press(InstallModsMessage::Open.into()),
                    button_with_icon(
                        icons::refresh_s(13),
                        tr(&self.ui_lang, "Check Mod Updates", "فحص تحديثات المودات"),
                        13,
                    )
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(LauncherTheme::style_button_glass)
                    .on_press_maybe(
                        self.updates
                            .check_handle
                            .is_none()
                            .then_some(ManageModsMessage::UpdateCheck.into())
                    ),
                    button_with_icon(
                        icons::file_jar(),
                        tr(&self.ui_lang, "Jarmod Patches", "باتشات Jarmod"),
                        13,
                    )
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(LauncherTheme::style_button_glass)
                    .on_press(ManageJarModsMessage::Open.into()),
                ]
                .spacing(6),
                self.get_mod_update_pane(tick_timer),
                self.get_collections_pane(),
                self.get_profiles_pane(selected_instance),
            ]
            .padding(12)
            .spacing(10),
        )
        .width(MODS_SIDEBAR_WIDTH)
        .style(LauncherTheme::style_scrollable_flat_dark)
        .height(Length::Fill)
    }

    fn get_collections_pane(&self) -> Column<'_> {
        let lang = &self.ui_lang;
        let collections = global_mod_collections();
        let mut col = column![
            widget::horizontal_rule(1).style(barthin),
            row![
                icons::file_zip_s(13).style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                }),
                widget::text(tr(lang, "Mod Collections", "مجموعات المودات"))
                    .size(14)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            widget::text(tr(
                lang,
                "Reusable mod bundles you can install into any instance.",
                "مجموعات مودات جاهزة يمكنك تركيبها في أي نسخة.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            button_with_icon(
                icons::new_s(12),
                tr(lang, "Create Collection...", "إنشاء مجموعة جديدة..."),
                12,
            )
            .padding([6, 10])
            .width(Length::Fill)
            .style(LauncherTheme::style_button_glass)
            .on_press(EditPresetsMessage::Open.into()),
        ]
        .spacing(6);

        if collections.is_empty() {
            col = col.push(
                widget::text(tr(
                    lang,
                    "No saved collections yet.",
                    "لا توجد مجموعات محفوظة بعد.",
                ))
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            );
        } else {
            for path in collections {
                let name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "collection".to_owned());
                col = col.push(
                    row![
                        widget::button(
                            row![
                                icons::download_s(11),
                                widget::text(name)
                                    .size(12)
                                    .wrapping(widget::text::Wrapping::None)
                                    .shaping(widget::text::Shaping::Advanced),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .padding([5, 8])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(ManageModsMessage::ApplyCollection(path.clone()).into()),
                        widget::button(icons::bin_s(11))
                            .padding([5, 7])
                            .style(LauncherTheme::style_button_danger)
                            .on_press(ManageModsMessage::DeleteCollection(path).into()),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                );
            }
        }

        col
    }

    fn get_profiles_pane(&self, selected_instance: &Instance) -> Column<'_> {
        let mut col = column![
            widget::horizontal_rule(1).style(barthin),
            widget::text(tr(&self.ui_lang, "Mod profiles", "بروفايلات المودات"))
                .size(14)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                &self.ui_lang,
                "Save enabled mods in this instance to toggle between sets.",
                "احفظ المودات المفعّلة في هذه النسخة للتبديل بينها.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            button_with_icon(
                icons::floppydisk_s(12),
                tr(&self.ui_lang, "Save current set...", "حفظ المجموعة الحالية..."),
                12,
            )
            .padding([5, 10])
            .width(Length::Fill)
            .style(LauncherTheme::style_button_glass)
            .on_press(ManageModsMessage::SaveProfile.into()),
        ]
        .spacing(6);

        for path in mod_profile_files(selected_instance) {
            let name = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "profile".to_owned());
            let label_row: Element<'_> = row![
                icons::play_s(11),
                widget::text(name)
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .into();
            col = col.push(
                row![
                    widget::button(label_row)
                        .width(Length::Fill)
                        .padding([5, 8])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(ManageModsMessage::ApplyProfile(path.clone()).into()),
                    widget::button(icons::bin_s(11))
                        .padding([5, 7])
                        .style(LauncherTheme::style_button_danger)
                        .on_press(ManageModsMessage::DeleteProfile(path).into()),
                ]
                .spacing(4),
            );
        }

        col
    }

    fn get_mod_update_pane(&'_ self, tick_timer: usize) -> Column<'_> {
        if self.updates.check_handle.is_some() {
            column![
                widget::container(
                    row![
                        icons::refresh_s(12).style(|t: &LauncherTheme| widget::text::Style {
                            color: Some(t.accent_primary()),
                        }),
                        widget::text(format!(
                            "{}{}",
                            tr(
                                &self.ui_lang,
                                "Checking updates",
                                "جارٍ فحص التحديثات"
                            ),
                            dots(tick_timer)
                        ))
                        .size(12)
                        .style(|t: &LauncherTheme| t.style_text(Color::Light))
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 10])
                .width(Length::Fill)
                .style(LauncherTheme::style_card_inner),
            ]
        } else if self.updates.available.is_empty() {
            column![]
        } else {
            let phase = LauncherTheme::pulse_wave(tick_timer);
            column![
                widget::container(
                    column![
                        row![
                            widget::container(
                                widget::text(self.updates.available.len().to_string())
                                    .size(11)
                            )
                            .padding([2, 7])
                            .style(LauncherTheme::style_badge_green),
                            widget::text(tr(
                                &self.ui_lang,
                                if self.updates.available.len() == 1 {
                                    "Update available"
                                } else {
                                    "Updates available"
                                },
                                if self.updates.available.len() == 1 {
                                    "تحديث متاح"
                                } else {
                                    "تحديثات متاحة"
                                },
                            ))
                            .size(13)
                            .style(|t: &LauncherTheme| t.style_text(Color::White))
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                        widget::column(self.updates.available.iter().enumerate().map(
                            |(i, (id, update_name, is_enabled))| {
                                let title = self
                                    .file_data
                                    .mod_index
                                    .mods
                                    .get(id)
                                    .map_or_default(|n| &*n.name);

                                let toggle = move |b| ManageModsMessage::UpdateCheckToggle(i, b).into();

                                widget::mouse_area(
                                    row![
                                        widget::checkbox("", *is_enabled)
                                            .size(14)
                                            .on_toggle(toggle),
                                        column![
                                            widget::text(title)
                                                .size(12)
                                                .style(|t: &LauncherTheme| t.style_text(Color::White))
                                                .shaping(widget::text::Shaping::Advanced),
                                            widget::text!("→ {update_name}")
                                                .size(10)
                                                .style(tsubtitle),
                                        ]
                                        .spacing(1),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                )
                                .on_press(toggle(!*is_enabled))
                                .into()
                            }
                        ))
                        .spacing(5),
                        button_with_icon(
                            icons::version_download_s(13),
                            tr(&self.ui_lang, "Update Selected", "تحديث المحدد"),
                            13,
                        )
                        .padding([7, 12])
                        .width(Length::Fill)
                        .style(move |t: &LauncherTheme, s| t.style_button_primary_pulse(s, phase))
                        .on_press(ManageModsMessage::UpdatePerform.into()),
                    ]
                    .spacing(8),
                )
                .padding(10)
                .width(Length::Fill)
                .style(LauncherTheme::style_card_accent),
            ]
        }
    }

    fn get_mod_installer_buttons(&'_ self, kind: InstanceKind) -> Element<'_> {
        match self.file_data.config.mod_type {
            Loader::Vanilla => match kind {
                InstanceKind::Client => column![
                    widget::text(tr(
                        &self.ui_lang,
                        "Install a mod loader:",
                        "تثبيت محمّل مودات:",
                    ))
                    .shaping(widget::text::Shaping::Advanced),
                    row![
                        install_ldr("Fabric")
                            .on_press(InstallFabricMessage::ScreenOpen { is_quilt: false }.into()),
                        install_ldr("Quilt")
                            .on_press(InstallFabricMessage::ScreenOpen { is_quilt: true }.into()),
                    ]
                    .spacing(5),
                    row![
                        install_ldr("Forge").on_press(Message::InstallForge(ForgeKind::Normal)),
                        install_ldr("NeoForge")
                            .on_press(Message::InstallForge(ForgeKind::NeoForge))
                    ]
                    .spacing(5),
                    install_ldr("OptiFine").on_press(InstallOptifineMessage::ScreenOpen.into())
                ]
                .spacing(5)
                .into(),
                InstanceKind::Server => column![
                    widget::text(tr(
                        &self.ui_lang,
                        "Install a mod loader:",
                        "تثبيت محمّل مودات:",
                    ))
                    .shaping(widget::text::Shaping::Advanced),
                    row![
                        install_ldr("Fabric")
                            .on_press(InstallFabricMessage::ScreenOpen { is_quilt: false }.into()),
                        install_ldr("Quilt")
                            .on_press(InstallFabricMessage::ScreenOpen { is_quilt: true }.into()),
                    ]
                    .spacing(5),
                    row![
                        install_ldr("Forge").on_press(Message::InstallForge(ForgeKind::Normal)),
                        install_ldr("NeoForge")
                            .on_press(Message::InstallForge(ForgeKind::NeoForge))
                    ]
                    .spacing(5),
                    row![
                        install_ldr("Bukkit").width(Length::Fill),
                        install_ldr("Spigot").width(Length::Fill)
                    ]
                    .spacing(5),
                    install_ldr("Paper")
                        .on_press(Message::InstallPaper(InstallPaperMessage::ScreenOpen)),
                ]
                .spacing(5)
                .into(),
            },

            Loader::Forge => widget::Column::new()
                .push_maybe(matches!(kind, InstanceKind::Client).then(|| {
                    Self::get_optifine_install_button(&self.ui_lang, &self.file_data.config)
                }))
                .push(Self::get_uninstall_panel(
                    &self.ui_lang,
                    self.file_data.config.mod_type,
                ))
                .spacing(5)
                .into(),
            Loader::OptiFine => column![
                widget::button(
                    widget::text(tr(
                        &self.ui_lang,
                        "Install Forge with OptiFine",
                        "تثبيت Forge مع OptiFine",
                    ))
                    .size(14)
                    .shaping(widget::text::Shaping::Advanced),
                )
                .on_press(Message::InstallForge(ForgeKind::OptiFine)),
                Self::get_uninstall_panel(&self.ui_lang, self.file_data.config.mod_type),
            ]
            .spacing(5)
            .into(),

            Loader::NeoForge | Loader::Fabric | Loader::Quilt | Loader::Paper => {
                Self::get_uninstall_panel(&self.ui_lang, self.file_data.config.mod_type).into()
            }

            _ => widget::text(format!(
                "{} {}",
                tr(&self.ui_lang, "Unknown mod type:", "نوع مود غير معروف:"),
                self.file_data.config.mod_type
            ))
            .shaping(widget::text::Shaping::Advanced)
            .into(),
        }
    }

    fn get_optifine_install_button(
        lang: &str,
        config: &InstanceConfigJson,
    ) -> widget::Button<'static, Message, LauncherTheme> {
        if let Some(optifine) = config
            .mod_type_info
            .as_ref()
            .and_then(|n| n.optifine_jar.clone())
        {
            widget::button(
                row![
                    icons::bin_s(14),
                    widget::text(tr(lang, "Uninstall OptiFine", "إلغاء تثبيت OptiFine"))
                        .size(14)
                        .shaping(widget::text::Shaping::Advanced)
                ]
                .align_y(Alignment::Center)
                .spacing(11)
                .padding(2),
            )
            .on_press_with(move || {
                Message::UninstallLoaderConfirm(
                    Box::new(ManageModsMessage::DeleteOptiforge(optifine.clone()).into()),
                    Loader::OptiFine,
                )
            })
        } else {
            widget::button(
                widget::text(tr(
                    lang,
                    "Install OptiFine with Forge",
                    "تثبيت OptiFine مع Forge",
                ))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            )
            .on_press(InstallOptifineMessage::ScreenOpen.into())
        }
    }

    fn get_uninstall_panel(
        lang: &str,
        mod_type: Loader,
    ) -> widget::Button<'static, Message, LauncherTheme> {
        widget::button(
            row![
                icons::bin_s(13),
                widget::text(format!(
                    "{} {mod_type}",
                    tr(lang, "Uninstall", "إلغاء تثبيت")
                ))
                .size(13)
                .shaping(widget::text::Shaping::Advanced)
            ]
            .align_y(Alignment::Center)
            .spacing(8)
            .padding(2),
        )
        .padding([7, 12])
        .width(Length::Fill)
        .style(LauncherTheme::style_button_danger)
        .on_press(Message::UninstallLoaderConfirm(
            Box::new(Message::UninstallLoaderStart),
            mod_type,
        ))
    }

    fn get_mod_list<'a>(&'a self, images: &'a ImageState) -> Element<'a> {
        if self.sorted_mods_list.is_empty() {
            return widget::container(
                column![
                    widget::image(IMG_LOGO.clone()).width(72),
                    widget::text(tr(&self.ui_lang, "No mods yet", "لا مودات بعد"))
                        .size(18)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        &self.ui_lang,
                        "Download mods from the store, add your own files with \"Add File...\", or start with recommended mods.",
                        "نزّل مودات من المتجر، أضف ملفاتك عبر «إضافة ملف...»، أو ابدأ بالمودات الموصى بها.",
                    ))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                    row![
                        button_with_icon(
                            icons::download_s(13),
                            tr(&self.ui_lang, "Open Mod Store", "فتح متجر المودات"),
                            14,
                        )
                        .padding([9, 16])
                        .style(LauncherTheme::style_button_primary)
                        .on_press(InstallModsMessage::Open.into()),
                        widget::button(
                            widget::text(tr(
                                &self.ui_lang,
                                "View Recommended Mods",
                                "عرض المودات الموصى بها",
                            ))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([9, 16])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(crate::state::RecommendedModMessage::Open.into()),
                    ]
                    .spacing(10),
                ]
                .spacing(12)
                .align_x(Alignment::Center),
            )
            .padding(32)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into();
        }

        let hamburger_open = matches!(self.ui_state.modal, Some(MenuEditModsModal::Submenu));
        let hamburger_dropdown = widget::button(
            row![icons::lines_s(12)]
                .align_y(Alignment::Center)
                .padding(1),
        )
        .padding([6, 10])
        .style(move |t: &LauncherTheme, s| t.style_button_pill(s, hamburger_open))
        .on_press(if hamburger_open {
            ManageModsMessage::SetModal(None).into()
        } else {
            ManageModsMessage::SetModal(Some(MenuEditModsModal::Submenu)).into()
        });

        // Duplicate detection: same mod name present more than once
        // (e.g. two versions, or enabled + .disabled copies).
        let mut seen_names = std::collections::HashSet::new();
        let mut seen_dups = std::collections::HashSet::new();
        let mut duplicate_names: Vec<String> = Vec::new();
        for entry in &self.sorted_mods_list {
            let key = entry.name().to_lowercase();
            if !seen_names.insert(key.clone()) && seen_dups.insert(key) {
                duplicate_names.push(entry.name().to_owned());
            }
        }

        let warn_no_loader = self.file_data.config.mod_type.is_vanilla()
            && self
                .sorted_mods_list
                .iter()
                .any(|n| n.project_type() == QueryType::Mods);

        let header_card = widget::container(
            widget::Column::new()
                .push_maybe(warn_no_loader.then_some(
                    widget::container(
                        widget::text(tr(
                            &self.ui_lang,
                            "You haven't installed any mod loader! Install Fabric/Forge/Quilt/NeoForge as per your mods.",
                            "لم تثبّت أي محمّل مودات! ثبّت Fabric/Forge/Quilt/NeoForge حسب موداتك.",
                        ))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(LauncherTheme::style_badge_amber),
                ))
                .push_maybe((!duplicate_names.is_empty()).then_some(
                    widget::container(
                        widget::text(format!(
                            "{} {}. {}",
                            tr(
                                &self.ui_lang,
                                "Possible duplicate mods:",
                                "مودات مكررة محتملة:"
                            ),
                            duplicate_names.join(", "),
                            tr(
                                &self.ui_lang,
                                "Keep only one version enabled.",
                                "أبقِ نسخة واحدة مفعّلة فقط."
                            )
                        ))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced),
                    )
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(LauncherTheme::style_badge_amber),
                ))
                .push(
                    row![
                        row![
                            hamburger_dropdown,
                            widget::button(
                                row![icons::search_s(12)]
                                    .align_y(Alignment::Center)
                                    .padding(1),
                            )
                            .padding([6, 10])
                            .style(|t: &LauncherTheme, s| t.style_button_pill(s, self.search.is_some()))
                            .on_press(
                                if self.search.is_some() {
                                    ManageModsMessage::SetSearch(None).into()
                                } else {
                                    Message::Multiple(vec![
                                        ManageModsMessage::SetSearch(Some(String::new())).into(),
                                        Message::CoreFocusNext,
                                    ])
                                }
                            ),
                            subbutton_with_icon(
                                icons::bin_s(12),
                                tr(&self.ui_lang, "Delete", "حذف"),
                            )
                            .style(if self.selection.selected_mods.is_empty() {
                                LauncherTheme::style_button_glass
                            } else {
                                LauncherTheme::style_button_danger
                            })
                            .on_press_maybe(
                                (!self.selection.selected_mods.is_empty())
                                    .then_some(ManageModsMessage::DeleteSelected.into())
                            ),
                            subbutton_with_icon(
                                icons::deselectall_s(12),
                                if matches!(self.selection.state, SelectedState::All) {
                                    tr(&self.ui_lang, "Unselect All", "إلغاء تحديد الكل")
                                } else {
                                    tr(&self.ui_lang, "Select All", "تحديد الكل")
                                },
                            )
                            .style(LauncherTheme::style_button_glass)
                            .on_press(ManageModsMessage::SelectAll.into()),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center)
                        .wrap(),
                        widget::horizontal_space(),
                        widget::container(
                            widget::text(format!(
                                "{} {}",
                                self.sorted_mods_list.len(),
                                tr(&self.ui_lang, "items", "عنصر")
                            ))
                            .size(11)
                            .shaping(widget::text::Shaping::Advanced),
                        )
                        .padding([3, 10])
                        .style(LauncherTheme::style_badge),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .push(self.get_content_filters())
                .push(
                    if self.selection.selected_mods.is_empty() {
                        widget::text(tr(
                            &self.ui_lang,
                            "Tip: click cards to select multiple items, or right-click a card for details",
                            "تلميح: انقر على البطاقات لتحديد عدة عناصر، أو انقر بزر أيمن لعرض التفاصيل",
                        ))
                        .shaping(widget::text::Shaping::Advanced)
                    } else {
                        widget::text(format!(
                            "{} {}",
                            self.selection.selected_mods.len(),
                            tr(
                                &self.ui_lang,
                                if self.selection.selected_mods.len() == 1 {
                                    "item selected"
                                } else {
                                    "items selected"
                                },
                                if self.selection.selected_mods.len() == 1 {
                                    "عنصر محدد"
                                } else {
                                    "عناصر محددة"
                                },
                            )
                        ))
                        .shaping(widget::text::Shaping::Advanced)
                    }
                    .size(11)
                    .style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_primary()),
                    }),
                )
                .push_maybe(self.search.as_ref().map(|search| {
                    widget::text_input(
                        tr(&self.ui_lang, "Search installed mods...", "بحث المودات المثبّتة..."),
                        search,
                    )
                    .padding([8, 12])
                    .size(13)
                    .on_input(|msg| ManageModsMessage::SetSearch(Some(msg)).into())
                }))
                .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(LauncherTheme::style_card);

        widget::container(
            column![
                widget::container(header_card).padding([12, 14]),
                widget::responsive(|s| self.get_mod_list_contents(s, images)),
            ]
            .spacing(4),
        )
        .style(|n| n.style_container_bg(0.0, None))
        .into()
    }

    fn get_content_filters(&self) -> Element<'_> {
        fn query_button(
            label: widget::Text<'_, LauncherTheme>,
            is_selected: bool,
            filter: Option<QueryType>,
        ) -> widget::Button<'_, Message, LauncherTheme> {
            widget::button(label.size(12))
                .padding([5, 11])
                .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_selected))
                .on_press(Message::ManageMods(ManageModsMessage::SetContentFilter(
                    filter,
                )))
        }

        row![query_button(
            widget::text(tr(&self.ui_lang, "All", "الكل")).shaping(widget::text::Shaping::Advanced),
            self.content_filter.is_none(),
            None
        )]
        .extend(QueryType::INDEX_SUPPORTED.iter().map(|filter| {
            let is_selected = self.content_filter.is_some_and(|n| n == *filter);
            let label = match filter {
                QueryType::Mods => tr(&self.ui_lang, "Mods", "المودات"),
                QueryType::ResourcePacks => tr(&self.ui_lang, "Resource Packs", "حزم الموارد"),
                QueryType::Shaders => tr(&self.ui_lang, "Shaders", "الشيدرز"),
                QueryType::ModPacks => tr(&self.ui_lang, "Modpacks", "المودباكات"),
                QueryType::DataPacks => tr(&self.ui_lang, "Data Packs", "الداتاباك"),
            };
            query_button(
                widget::text(label).shaping(widget::text::Shaping::Advanced),
                is_selected,
                Some(*filter),
            )
            .into()
        }))
        .spacing(6)
        .wrap()
        .into()
    }

    fn get_mod_list_contents<'a>(
        &'a self,
        size: iced::Size,
        images: &'a ImageState,
    ) -> Element<'a> {
        let search_lower = self.search.as_deref().map(str::to_lowercase);
        let items: Vec<Element<'a>> = self
            .sorted_mods_list
            .iter()
            .filter(|n| {
                if self.content_filter.is_some_and(|f| f != n.project_type()) {
                    return false;
                }
                let Some(search) = &search_lower else {
                    return true;
                };
                n.name().to_lowercase().contains(search)
            })
            .map(|mod_list_entry| self.render_mod_entry(mod_list_entry, size, images))
            .collect();

        if items.is_empty() {
            let lang = &self.ui_lang;
            let is_searching = self.search.as_deref().is_some_and(|s| !s.is_empty());
            let card = widget::container(
                column![
                    widget::text(if is_searching {
                        tr(lang, "No matching items found", "لم يتم العثور على نتائج مطابقة")
                    } else {
                        tr(lang, "Nothing installed in this category yet", "لا يوجد شيء مثبّت في هذا القسم بعد")
                    })
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                    row![]
                        .push_maybe(is_searching.then(|| {
                            widget::button(
                                widget::text(tr(lang, "Clear search", "مسح البحث"))
                                    .size(13)
                                    .shaping(widget::text::Shaping::Advanced),
                            )
                            .padding([7, 14])
                            .style(LauncherTheme::style_button_glass)
                            .on_press(ManageModsMessage::SetSearch(None).into())
                        }))
                        .push(
                            button_with_icon(
                                icons::download_s(13),
                                tr(lang, "Browse Mod Store", "تصفح متجر المودات"),
                                13,
                            )
                            .padding([7, 16])
                            .style(LauncherTheme::style_button_primary)
                            .on_press(InstallModsMessage::Open.into()),
                        )
                        .spacing(8),
                ]
                .spacing(12)
                .align_x(Alignment::Center),
            )
            .padding(28)
            .style(LauncherTheme::style_card);

            return widget::center(card).width(Length::Fill).height(Length::Fill).into();
        }

        widget::scrollable(
            widget::column(items)
                .spacing(8)
                .padding([4, 14])
                .width(Length::Fill),
        )
        .id(widget::scrollable::Id::new("MenuEditMods:mods"))
        .on_scroll(|viewport| ManageModsMessage::ListScrolled(viewport.absolute_offset()).into())
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

fn mod_profile_files(instance: &Instance) -> Vec<std::path::PathBuf> {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};

    type ProfileCache = HashMap<std::path::PathBuf, (Instant, Vec<std::path::PathBuf>)>;
    static CACHE: LazyLock<Mutex<ProfileCache>> = LazyLock::new(|| Mutex::new(HashMap::new()));

    let dir = instance.get_dot_minecraft_path().join("modprofiles");
    if let Ok(cache) = CACHE.lock()
        && let Some((at, files)) = cache.get(&dir)
        && at.elapsed() < Duration::from_secs(3)
    {
        return files.clone();
    }

    let files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .map(|read_dir| {
            let mut list: Vec<std::path::PathBuf> = read_dir
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("txt"))
                })
                .collect();
            list.sort();
            list
        })
        .unwrap_or_default();

    if let Ok(mut cache) = CACHE.lock() {
        if cache.len() > 32 {
            cache.clear();
        }
        cache.insert(dir, (Instant::now(), files.clone()));
    }
    files
}

fn global_mod_collections() -> Vec<std::path::PathBuf> {
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};

    static CACHE: LazyLock<Mutex<Option<(Instant, Vec<std::path::PathBuf>)>>> =
        LazyLock::new(|| Mutex::new(None));

    if let Ok(cache) = CACHE.lock()
        && let Some((at, files)) = cache.as_ref()
        && at.elapsed() < Duration::from_secs(2)
    {
        return files.clone();
    }

    let dir = ql_core::LAUNCHER_DIR.join("collections");
    let files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .map(|read_dir| {
            let mut list: Vec<std::path::PathBuf> = read_dir
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("qmp"))
                })
                .collect();
            list.sort();
            list
        })
        .unwrap_or_default();

    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((Instant::now(), files.clone()));
    }
    files
}

fn install_ldr(loader: &str) -> widget::Button<'_, Message, LauncherTheme> {
    widget::button(widget::text(loader).size(14)).width(90)
}
