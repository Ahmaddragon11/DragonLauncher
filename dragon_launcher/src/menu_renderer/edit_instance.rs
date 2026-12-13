use crate::{
    icons,
    menu_renderer::{
        Column, FONT_MONO, INSTANCE_ICON_CHOICES, button_with_icon, cached_local_image,
        checkered_list, instance_icon_handle, instance_icon_id, instance_skin_path,
        settings::PREFIX_EXPLANATION, tr, tsubtitle,
    },
    state::{
        CustomJarState, EditInstanceMessage, ListMessage, MenuEditInstance, Message, NONE_JAR_NAME,
    },
    stylesheet::{color::Color, styles::LauncherTheme},
};
use iced::{
    Alignment, Length,
    widget::{self, column, horizontal_space, row},
};
use ql_core::{Instance, InstanceKind};
use ql_core::{
    JavaVersion,
    json::{
        GlobalSettings,
        instance_config::{MainClassMode, PerformanceProfile, PreLaunchPrefixMode},
    },
};

use super::Element;

const LOG_DIALOG: &str = r"Once disabled, logs will be printed in launcher STDOUT.
Run the launcher executable from the terminal/command prompt to see it";

const RES_DIALOG: &str = r"(Leave empty for default)
Common resolutions: 854x480, 1366x768, 1920x1080, 2560x1440, 3840x2160";

const JARMOD_DIALOG: &str = r"For *replacing* the Minecraft JAR, not adding to it.
To patch your existing JAR file, use 'Mods->Jarmod Patches'";

impl MenuEditInstance {
    pub fn view<'a>(
        &'a self,
        selected_instance: &Instance,
        jar_choices: Option<&'a CustomJarState>,
    ) -> Element<'a> {
        widget::scrollable(checkered_list([
            self.item_header_and_rename(selected_instance),
            self.item_instance_icon(selected_instance),
            self.item_skin(selected_instance),
            self.item_mem_alloc(),
            self.item_performance(),
            // Instance type specific settings
            match selected_instance.kind {
                InstanceKind::Client => column![
                    resolution_dialog(
                        &self.ui_lang,
                        self.config.global_settings.as_ref(),
                        |n| EditInstanceMessage::WindowWidthChanged(n).into(),
                        |n| EditInstanceMessage::WindowHeightChanged(n).into(),
                    ),
                    column![
                        widget::checkbox(
                            tr(
                                &self.ui_lang,
                                "DEBUG: Enable log system (recommended)",
                                "DEBUG: تفعيل نظام السجلات (موصى به)",
                            ),
                            self.config.enable_logger.unwrap_or(true)
                        )
                        .text_shaping(widget::text::Shaping::Advanced)
                        .on_toggle(|t| EditInstanceMessage::LoggingToggle(t).into()),
                        widget::text(tr(
                            &self.ui_lang,
                            LOG_DIALOG,
                            "عند الإيقاف، ستُطبع السجلات في STDOUT الخاص باللانشر.\nشغّل ملف اللانشر من الطرفية/موجه الأوامر لرؤيتها",
                        ))
                        .size(12)
                        .style(tsubtitle)
                        .shaping(widget::text::Shaping::Advanced),
                    ]
                    .width(Length::Fill)
                    .spacing(6),
                ]
                .spacing(16),
                InstanceKind::Server => column![
                    widget::text(tr(&self.ui_lang, "Server Configuration", "إعدادات السيرفر"))
                        .size(16)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    button_with_icon(
                        icons::edit_s(13),
                        tr(
                            &self.ui_lang,
                            "Edit server.properties",
                            "تعديل server.properties",
                        ),
                        14,
                    )
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::CoreOpenPath(
                        selected_instance
                            .get_dot_minecraft_path()
                            .join("server.properties"),
                    ))
                ]
                .spacing(10),
            },
            self.item_args(),
            self.item_java_override(),
            self.item_custom_jar(jar_choices),
            item_footer(&self.ui_lang, selected_instance.kind),
        ]))
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    }

    fn item_header_and_rename(&self, selected_instance: &Instance) -> Column<'_> {
        let loader_label = format!(
            "{} {}",
            self.config.mod_type,
            if selected_instance.is_server() {
                tr(&self.ui_lang, "Server", "سيرفر")
            } else {
                tr(&self.ui_lang, "Client", "نسخة")
            }
        );

        let name_pill = widget::button(
            row![
                widget::text(selected_instance.get_name().to_owned())
                    .size(14)
                    .font(FONT_MONO)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                icons::edit_s(12).style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(LauncherTheme::style_button_glass)
        .on_press(EditInstanceMessage::RenameToggle.into());

        let loader_pill = widget::container(
            widget::text(loader_label)
                .size(13)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([6, 12])
        .style(LauncherTheme::style_badge);

        column![
            row![
                column![
                    widget::text(match selected_instance.kind {
                        InstanceKind::Client => tr(&self.ui_lang, "Edit Instance", "تعديل النسخة"),
                        InstanceKind::Server => tr(&self.ui_lang, "Edit Server", "تعديل السيرفر"),
                    })
                    .size(22)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                    widget::text(tr(
                        &self.ui_lang,
                        "Settings below apply to this instance only and are saved automatically.",
                        "الإعدادات التالية تنطبق على هذه النسخة فقط وتُحفظ تلقائيًا.",
                    ))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(4),
                horizontal_space(),
                row![name_pill, loader_pill]
                    .spacing(8)
                    .align_y(Alignment::Center),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .width(Length::Fill)
        .spacing(12)
        .push_maybe(self.state_rename.is_editing.then_some(
            widget::container(
                row![
                    widget::text_input(
                        if selected_instance.is_server() {
                            tr(&self.ui_lang, "Rename Server", "إعادة تسمية السيرفر")
                        } else {
                            tr(&self.ui_lang, "Rename Instance", "إعادة تسمية النسخة")
                        },
                        &self.state_rename.name,
                    )
                    .padding([8, 12])
                    .on_input(|n| EditInstanceMessage::RenameEdit(n).into())
                    .on_submit(EditInstanceMessage::RenameApply.into())
                    .width(Length::Fill),
                    widget::button(
                        widget::text(tr(&self.ui_lang, "Rename", "إعادة تسمية"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([8, 16])
                    .style(LauncherTheme::style_button_primary)
                    .on_press(EditInstanceMessage::RenameApply.into()),
                    widget::button(
                        widget::text(tr(&self.ui_lang, "Cancel", "إلغاء"))
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([8, 14])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(EditInstanceMessage::RenameToggle.into()),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding(10)
            .width(Length::Fill)
            .style(LauncherTheme::style_card_inner),
        ))
    }

    fn item_instance_icon(&self, selected_instance: &Instance) -> Column<'_> {
        let current = instance_icon_id(selected_instance);
        let no_icon_selected = current.is_none();

        let header = row![
            column![
                widget::text(tr(&self.ui_lang, "Instance Icon (3D Blocks)", "أيقونة النسخة (بلوكات ثلاثية الأبعاد)"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    &self.ui_lang,
                    "Pick a 3D isometric Minecraft block or edition icon. Shown in the sidebar and Play screen.",
                    "اختر أيقونة بلوك ماين كرافت ثلاثي الأبعاد أو إصدار. تظهر في الشريط الجانبي وشاشة اللعب.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ]
            .spacing(3),
            horizontal_space(),
            widget::button(
                widget::text(tr(&self.ui_lang, "Default", "افتراضي"))
                    .size(12)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([6, 12])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, no_icon_selected))
            .on_press(EditInstanceMessage::SetInstanceIcon(None).into()),
        ]
        .align_y(Alignment::Center)
        .spacing(10);

        let tiles = widget::row(INSTANCE_ICON_CHOICES.iter().map(|(id, label)| {
            let is_selected = current.as_deref() == Some(*id);
            let display = tr(
                &self.ui_lang,
                match *id {
                    "edition_vanilla" => "Vanilla",
                    "edition_modded" => "Modded",
                    "edition_survival" => "Survival",
                    _ => *label,
                },
                match *id {
                    "edition_java" => "جافا",
                    "edition_vanilla" => "فانيليا",
                    "edition_modded" => "مودات",
                    "edition_modpack" => "حزمة",
                    "edition_server" => "سيرفر",
                    "edition_survival" => "بقاء",
                    "edition_performance" => "أداء",
                    "grass" => "عشب",
                    "dirt" => "تراب",
                    "stone" => "حجر",
                    "cobblestone" => "مرصوف",
                    "oak_log" => "خشب بلوط",
                    "crafting" => "صياغة",
                    "furnace" => "فرن",
                    "chest" => "صندوق",
                    "bookshelf" => "كتب",
                    "enchanting_table" => "سحر",
                    "beacon" => "منارة",
                    "tnt" => "TNT",
                    "diamond_ore" => "خام ألماس",
                    "diamond_block" => "ألماس",
                    "emerald_block" => "زمرد",
                    "gold_block" => "ذهب",
                    "iron_block" => "حديد",
                    "netherite_block" => "نذرايت",
                    "redstone_ore" => "ريدستون",
                    "lapis_block" => "لازورد",
                    "obsidian" => "أوبسيديان",
                    "crying_obsidian" => "أوبسيديان باكٍ",
                    "glowstone" => "حجر مضيء",
                    "magma" => "ماغما",
                    "amethyst" => "جمشت",
                    "ice" => "جليد",
                    "slime" => "سلايم",
                    "honey" => "عسل",
                    "sculk" => "سكالك",
                    "end_stone" => "حجر النهاية",
                    "creeper" => "كريبر",
                    "pumpkin" => "يقطين",
                    _ => *label,
                },
            );
            let icon_el: Element<'_> = if let Some(handle) = instance_icon_handle(id) {
                widget::image(handle).width(44).into()
            } else {
                icons::file_jar_s(32).into()
            };
            widget::button(
                column![
                    icon_el,
                    widget::text(display)
                        .size(10)
                        .wrapping(widget::text::Wrapping::None)
                        .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(5)
                .align_x(Alignment::Center)
                .width(Length::Fill),
            )
            .width(90)
            .padding([8, 4])
            .style(move |t: &LauncherTheme, s| t.style_button_tile(s, is_selected))
            .on_press(EditInstanceMessage::SetInstanceIcon(Some((*id).to_owned())).into())
            .into()
        }))
        .spacing(8)
        .wrap();

        column![header, tiles].spacing(12).width(Length::Fill)
    }

    fn item_skin(&self, selected_instance: &Instance) -> Column<'_> {
        let skin_path = instance_skin_path(&selected_instance.get_instance_path());
        let has_skin = skin_path.exists();

        let preview: Element<'_> = if has_skin {
            let img_el: Element<'_> = if let Some(handle) = cached_local_image(&skin_path, 128) {
                widget::image(handle).height(52).into()
            } else {
                icons::file_s(24).into()
            };
            widget::container(img_el)
                .width(64)
                .height(64)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(LauncherTheme::style_card_inner)
                .into()
        } else {
            widget::container(
                icons::file_s(24).style(|t: &LauncherTheme| widget::text::Style {
                    color: Some(t.accent_primary()),
                }),
            )
            .width(56)
            .height(56)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(LauncherTheme::style_card_inner)
            .into()
        };

        let actions = row![
            button_with_icon(
                icons::edit_s(13),
                tr(&self.ui_lang, "Choose Skin...", "اختيار سكن..."),
                13,
            )
            .padding([9, 16])
            .style(LauncherTheme::style_button_primary)
            .on_press(EditInstanceMessage::PickSkin.into()),
        ]
        .push_maybe(has_skin.then_some(
            button_with_icon(
                icons::bin_s(13),
                tr(&self.ui_lang, "Remove Skin", "حذف السكن"),
                13,
            )
            .padding([9, 14])
            .style(LauncherTheme::style_button_danger)
            .on_press(EditInstanceMessage::RemoveSkin.into()),
        ))
        .spacing(8)
        .align_y(Alignment::Center);

        column![
            row![
                preview,
                column![
                    widget::text(tr(&self.ui_lang, "Player Skin", "سكن اللاعب"))
                        .size(16)
                        .style(|t: &LauncherTheme| t.style_text(Color::White))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(if has_skin {
                        tr(
                            &self.ui_lang,
                            "Custom skin saved for this instance. Use a skin mod (e.g. CustomSkinLoader) to wear it in-game.",
                            "تم حفظ سكن مخصص لهذه النسخة. استخدم مود سكنات (مثل CustomSkinLoader) لارتدائه داخل اللعبة.",
                        )
                    } else {
                        tr(
                            &self.ui_lang,
                            "No custom skin saved yet. Saved per instance for offline/modded setups.",
                            "لا يوجد سكن مخصص محفوظ بعد. يُحفظ لكل نسخة للاستخدام المحلي أو مع المودات.",
                        )
                    })
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(4)
                .width(Length::Fill),
                actions,
            ]
            .spacing(14)
            .align_y(Alignment::Center),
        ]
        .width(Length::Fill)
    }

    fn item_args(&self) -> Column<'_> {
        let current_mode = self.config.global_java_args_enable.unwrap_or(true);
        let prefix_mode = self.config.pre_launch_prefix_mode.unwrap_or_default();

        let sp = || widget::Space::with_height(6);

        column![
            row![
                widget::text(tr(&self.ui_lang, "Java Arguments", "وسائط Java"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
                widget::checkbox(
                    tr(
                        &self.ui_lang,
                        "Use global arguments",
                        "استخدام الوسائط العامة"
                    ),
                    current_mode,
                )
                .text_shaping(widget::text::Shaping::Advanced)
                .on_toggle(|t| EditInstanceMessage::JavaArgsModeChanged(t).into())
                .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
                .size(14)
                .text_size(12)
            ]
            .align_y(Alignment::Center),
            get_args_list(&self.ui_lang, self.config.java_args.as_deref(), |n| {
                Message::EditInstance(EditInstanceMessage::JavaArgs(n))
            }),
            sp(),
            widget::text(tr(&self.ui_lang, "Game Arguments", "وسائط اللعبة"))
                .size(15)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            get_args_list(&self.ui_lang, self.config.game_args.as_deref(), |n| {
                Message::EditInstance(EditInstanceMessage::GameArgs(n))
            }),
            sp(),
            self.item_args_prefix(prefix_mode),
            sp(),
            self.item_env_vars(),
            sp(),
            args_split_by_space(&self.ui_lang, self.arg_split_by_space),
        ]
        .spacing(8)
        .width(Length::Fill)
    }

    fn item_args_prefix(&self, prefix_mode: PreLaunchPrefixMode) -> Column<'_> {
        let checkbox = widget::checkbox(
            tr(
                &self.ui_lang,
                "Use global prefix",
                "استخدام البادئة العامة",
            ),
            !prefix_mode.is_disabled(),
        )
        .text_shaping(widget::text::Shaping::Advanced)
        .on_toggle(|t| {
            EditInstanceMessage::PreLaunchPrefixModeChanged(if t {
                PreLaunchPrefixMode::default()
            } else {
                PreLaunchPrefixMode::Disable
            })
            .into()
        })
        .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
        .size(14)
        .text_size(12);

        column![
            row![
                widget::text(tr(
                    &self.ui_lang,
                    "Pre-launch Prefix",
                    "البادئة قبل التشغيل"
                ))
                .size(15)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .width(Length::Fill)
                .shaping(widget::text::Shaping::Advanced),
                checkbox
            ]
            .align_y(Alignment::Center),
            row![get_args_list(
                &self.ui_lang,
                self.config
                    .global_settings
                    .as_ref()
                    .and_then(|n| n.pre_launch_prefix.as_deref()),
                |n| EditInstanceMessage::PreLaunchPrefix(n).into(),
            )]
            .push_maybe(
                (!prefix_mode.is_disabled()).then_some(
                    widget::column(
                        [
                            PreLaunchPrefixMode::CombineGlobalLocal,
                            PreLaunchPrefixMode::CombineLocalGlobal,
                        ]
                        .iter()
                        .map(|n| {
                            let desc = if self.ui_lang == "ar" {
                                match n {
                                    PreLaunchPrefixMode::CombineGlobalLocal => {
                                        "العامة ثم الخاصة بالنسخة"
                                    }
                                    PreLaunchPrefixMode::CombineLocalGlobal => {
                                        "الخاصة بالنسخة ثم العامة"
                                    }
                                    PreLaunchPrefixMode::Disable => "معطّلة",
                                }
                            } else {
                                n.get_description()
                            };
                            widget::radio(desc, *n, Some(prefix_mode), |n| {
                                Message::EditInstance(
                                    EditInstanceMessage::PreLaunchPrefixModeChanged(n),
                                )
                            })
                            .text_shaping(widget::text::Shaping::Advanced)
                            .style(|t: &LauncherTheme, s| t.style_radio(s, Color::SecondLight))
                            .size(12)
                            .text_size(11)
                            .into()
                        }),
                    )
                    .spacing(3),
                ),
            )
            .spacing(10),
            widget::text(tr(
                &self.ui_lang,
                PREFIX_EXPLANATION,
                "أوامر تُضاف قبل أمر تشغيل اللعبة\nمثال: prime-run/gamemoderun/mangohud",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .width(Length::Fill)
        .spacing(7)
    }

    fn item_env_vars(&self) -> Column<'_> {
        column![
            widget::text(tr(&self.ui_lang, "Environment Variables", "متغيرات البيئة"))
                .size(15)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            get_args_list(
                &self.ui_lang,
                self.config
                    .global_settings
                    .as_ref()
                    .and_then(|n| n.env_vars.as_deref()),
                |n| Message::EditInstance(EditInstanceMessage::EnvVars(n)),
            ),
            widget::text(tr(
                &self.ui_lang,
                "Format: KEY=VALUE (e.g., JAVA_OPTS=-Xmx2G) — applied when launching this instance.",
                "الصيغة: KEY=VALUE (مثال: JAVA_OPTS=-Xmx2G) — تُطبَّق عند تشغيل هذه النسخة.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .width(Length::Fill)
        .spacing(7)
    }

    fn item_mem_alloc(&self) -> Column<'_> {
        const MEM_256_MB_IN_TWOS_EXPONENT: f32 = 8_f32;
        const DEFAULT_MAX_MEMORY: u64 = 16 * 1024 * 1024 * 1024;
        let total_memory_bytes = self
            .state_ram
            .system
            .as_ref()
            .map_or(DEFAULT_MAX_MEMORY, sysinfo::System::total_memory);
        let total_memory_mb = total_memory_bytes as f32 / 1024_f32.powf(2.0);
        let mem_max_in_twos_exponent: f32 = total_memory_mb.ln().max(256_f32.ln()) / 2_f32.ln();
        let mem_warning_threshold = ((total_memory_mb) * 0.7) as usize;

        let current_mb = self.config.ram_in_mb;
        let half_mb = ((total_memory_mb * 0.5) as usize).clamp(1024, 65536);
        let is_low = current_mb == 2048;
        let is_balanced = current_mb == 4096;
        let is_high = current_mb.abs_diff(half_mb) <= 256 && !is_low && !is_balanced;
        let total_gb = total_memory_mb / 1024.0;
        let current_gb = current_mb as f32 / 1024.0;
        let pct = if total_memory_mb > 0.0 {
            ((current_mb as f32 / total_memory_mb) * 100.0).round() as usize
        } else {
            0
        };
        let high_gb_label = if self.ui_lang == "ar" {
            format!("عالٍ (50% · {:.0} GB)", half_mb as f32 / 1024.0)
        } else {
            format!("High (50% · {:.0} GB)", half_mb as f32 / 1024.0)
        };
        let ram_gauge_badge = widget::container(
            widget::text(format!("{current_gb:.1} / {total_gb:.0} GB ({pct}%)"))
                .size(11)
                .font(FONT_MONO),
        )
        .padding([4, 10])
        .style(move |t: &LauncherTheme| {
            if pct > 70 {
                widget::container::Style {
                    background: Some(iced::Background::Color(t.accent_danger().scale_alpha(0.18))),
                    text_color: Some(t.accent_danger()),
                    border: iced::Border {
                        color: t.accent_danger().scale_alpha(0.45),
                        width: 1.0,
                        radius: 999.0.into(),
                    },
                    ..Default::default()
                }
            } else if pct >= 50 {
                t.style_badge_amber()
            } else {
                t.style_badge()
            }
        });

        column![
            row![
                widget::text(tr(&self.ui_lang, "Allocated Memory", "الذاكرة المخصصة"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .shaping(widget::text::Shaping::Advanced),
                horizontal_space(),
                ram_gauge_badge,
            ]
            .align_y(Alignment::Center),
            widget::text(tr(
                &self.ui_lang,
                "• Normal Minecraft: 2–3 GB   • Old versions: 512 MB–1 GB   • Heavy modpacks: 4–8 GB+",
                "• ماين كرافت العادية: 2-3 GB   • الإصدارات القديمة: 512 MB-1 GB   • حزم المودات الثقيلة: 4-8 GB+",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            row![
                widget::text(&self.state_ram.slider_text)
                    .size(20)
                    .font(FONT_MONO)
                    .style(|t: &LauncherTheme| widget::text::Style {
                        color: Some(t.accent_primary()),
                    })
                    .width(105),
                widget::slider(
                    MEM_256_MB_IN_TWOS_EXPONENT..=mem_max_in_twos_exponent,
                    self.state_ram.slider_value,
                    |n| EditInstanceMessage::MemoryChanged(n).into()
                )
                .step(0.1f32)
                .width(Length::Fill),
                widget::text_input("2048", &self.state_ram.memory_input)
                    .on_input(|n| EditInstanceMessage::MemoryInputChanged(n).into())
                    .font(FONT_MONO)
                    .padding([6, 10])
                    .width(78)
                    .size(13),
                widget::text("MB")
                    .size(12)
                    .font(FONT_MONO)
                    .style(tsubtitle),
            ]
            .align_y(Alignment::Center)
            .spacing(12),
            row![
                widget::text(tr(&self.ui_lang, "Presets:", "القوالب الجاهزة:"))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::button(
                    widget::text(tr(&self.ui_lang, "Low (2 GB)", "منخفض (2 GB)"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                )
                .padding([6, 12])
                .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_low))
                .on_press(EditInstanceMessage::PerformancePreset("low".to_owned()).into()),
                widget::button(
                    widget::text(tr(&self.ui_lang, "Balanced (4 GB)", "متوازن (4 GB)"))
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                )
                .padding([6, 12])
                .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_balanced))
                .on_press(EditInstanceMessage::PerformancePreset("balanced".to_owned()).into()),
                widget::button(
                    widget::text(high_gb_label)
                        .size(12)
                        .shaping(widget::text::Shaping::Advanced)
                )
                .padding([6, 12])
                .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_high))
                .on_press(EditInstanceMessage::PerformancePreset("high".to_owned()).into()),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .wrap(),
        ]
        .push_maybe((self.config.ram_in_mb > mem_warning_threshold).then_some(
            widget::container(
                widget::text(tr(
                    &self.ui_lang,
                    "Warning: Very high RAM allocated (> 70% of system memory). Your system may struggle.",
                    "تحذير: الرام المخصص عالٍ جدًا (أكثر من 70% من ذاكرة النظام). قد يتأثر أداء جهازك.",
                ))
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(LauncherTheme::style_badge_amber),
        ))
        .spacing(10)
        .width(Length::Fill)
    }

    fn item_performance(&self) -> Column<'_> {
        let profile = self.config.performance_profile;

        let profile_pills = widget::row(PerformanceProfile::ALL.iter().map(|n| {
            let is_selected = *n == profile;
            let label = match n {
                PerformanceProfile::Default => {
                    tr(&self.ui_lang, "Default (no changes)", "افتراضي (بلا تغيير)")
                }
                PerformanceProfile::Balanced => tr(&self.ui_lang, "Balanced", "متوازن"),
                PerformanceProfile::Performance => tr(&self.ui_lang, "Performance", "أداء عالٍ"),
                PerformanceProfile::UltraPerformance => {
                    tr(&self.ui_lang, "Ultra performance", "أداء فائق")
                }
                PerformanceProfile::ExtremePerformance => {
                    tr(&self.ui_lang, "Extreme performance", "أداء أقصى")
                }
                PerformanceProfile::LowEnd => tr(&self.ui_lang, "Low-end", "أجهزة ضعيفة"),
            };
            widget::button(
                widget::text(label)
                    .size(13)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([7, 14])
            .style(move |t: &LauncherTheme, s| t.style_button_pill(s, is_selected))
            .on_press(EditInstanceMessage::PerformanceProfileChanged(*n).into())
            .into()
        }))
        .spacing(8)
        .wrap();

        let profile_details = if self.ui_lang == "ar" {
            match profile {
                PerformanceProfile::Default => {
                    "إعدادات ماين كرافت الافتراضية دون تعديل خيارات JVM أو options.txt."
                }
                PerformanceProfile::Balanced => {
                    "خيارات G1GC متوازنة مع تقليل التقطيع، ومسافة عرض 12 لتحسين الاستقرار والجودة معًا."
                }
                PerformanceProfile::Performance => {
                    "خيارات Aikar G1GC متقدمة، تقليل الجسيمات وإلغاء الظلال والغيوم لمعدل إطارات أعلى."
                }
                PerformanceProfile::UltraPerformance => {
                    "تهيئة كاملة للذاكرة (-Xms + AlwaysPreTouch) ومسافة عرض 8 ورسوميات سريعة لأداء فائق."
                }
                PerformanceProfile::ExtremePerformance => {
                    "أقصى معدل إطارات: مسافة عرض 6، إيقاف VSync والمؤثرات غير الضرورية وتهيئة كاملة للذاكرة."
                }
                PerformanceProfile::LowEnd => {
                    "خفيف للأجهزة الضعيفة: تقليل استهلاك المعالج والذاكرة مع مسافة عرض 6 ورسوميات سريعة."
                }
            }
        } else {
            profile.get_details()
        };

        column![
            widget::text(tr(&self.ui_lang, "Performance", "الأداء"))
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                &self.ui_lang,
                "Preset JVM/G1GC flags and options.txt tweaks for this instance. Your own Java arguments always win on conflicts.",
                "إعدادات JVM/G1GC جاهزة وتعديلات options.txt لهذه النسخة. وسائط Java الخاصة بك تسبق دائمًا عند التعارض.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            profile_pills,
            widget::container(
                widget::text(profile_details)
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(LauncherTheme::style_card_inner),
            widget::checkbox(
                tr(
                    &self.ui_lang,
                    "Apply JVM preset at launch",
                    "تطبيق إعدادات JVM الجاهزة عند التشغيل",
                ),
                self.config.performance_jvm_preset_enabled.unwrap_or(true),
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .on_toggle(|t| EditInstanceMessage::PerformanceJvmPresetToggle(t).into())
            .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::Light)))
            .size(14)
            .text_size(13),
            widget::checkbox(
                tr(
                    &self.ui_lang,
                    "Apply options.txt tweaks at launch (client only)",
                    "تطبيق تعديلات options.txt عند التشغيل (لنسخة اللعب فقط)",
                ),
                self.config.performance_options_txt_enabled.unwrap_or(true),
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .on_toggle(|t| EditInstanceMessage::PerformanceOptionsTxtToggle(t).into())
            .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::Light)))
            .size(14)
            .text_size(13),
            widget::checkbox(
                tr(
                    &self.ui_lang,
                    "Disable animations/effects (deep tweaks, client only)",
                    "إيقاف الرسوم المتحركة والمؤثرات (تعديلات عميقة، لنسخة اللعب فقط)",
                ),
                self.config
                    .performance_deep_tweaks_enabled
                    .unwrap_or_else(|| profile.deep_tweaks_by_default()),
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .on_toggle(|t| EditInstanceMessage::PerformanceDeepTweaksToggle(t).into())
            .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::Light)))
            .size(14)
            .text_size(13),
            widget::text(tr(
                &self.ui_lang,
                "Deep tweaks disable view bobbing, clouds, smooth lighting, entity shadows, ambient occlusion & VSync. Toggles only apply when the profile is not Default.",
                "التعديلات العميقة توقف اهتزاز العرض، الغيوم، الإضاءة الناعمة، ظلال الكيانات، الظل المحيطي وVSync. وتعمل فقط عند اختيار ملف أداء غير الافتراضي.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(9)
        .width(Length::Fill)
    }

    fn item_java_override(&self) -> Column<'_> {
        fn radio(
            l: &str,
            a: bool,
            b: Option<bool>,
            f: impl Fn() -> Message,
        ) -> widget::Radio<'_, Message, LauncherTheme> {
            widget::radio(l, a, b, |n| if n { f() } else { Message::Nothing })
                .text_shaping(widget::text::Shaping::Advanced)
                .text_size(13)
                .size(14)
        }

        let java_override = self.config.java_override.as_deref().unwrap_or_default();
        let java_override_ver = self.config.java_override_version;
        column![
            widget::text(tr(&self.ui_lang, "Java Runtime", "بيئة جافا (Java)"))
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            radio(
                tr(
                    &self.ui_lang,
                    "Auto-managed by launcher",
                    "يديره اللانشر تلقائيًا"
                ),
                true,
                Some(java_override.trim().is_empty() && java_override_ver.is_none()),
                || EditInstanceMessage::JavaOverride(String::new()).into()
            ),
            row![radio(
                tr(&self.ui_lang, "Specific Java version", "إصدار Java محدد"),
                true,
                Some(java_override_ver.is_some()),
                || EditInstanceMessage::JavaOverrideVersion(25).into()
            )]
            .push_maybe(java_override_ver.map(|n| {
                widget::row(JavaVersion::ALL.iter().map(|v| {
                    let v = *v as usize;
                    widget::button(widget::text(format!("Java {v}")).size(12))
                        .padding([4, 10])
                        .style(move |t: &LauncherTheme, s| t.style_button_pill(s, v == n))
                        .on_press(EditInstanceMessage::JavaOverrideVersion(v).into())
                        .into()
                }))
                .spacing(6)
                .wrap()
            }))
            .spacing(12)
            .align_y(Alignment::Center),
            radio(
                tr(&self.ui_lang, "Custom path", "مسار مخصص"),
                true,
                Some(!java_override.trim().is_empty()),
                || EditInstanceMessage::JavaOverride("path/to/java".to_owned()).into()
            ),
            row![
                widget::Space::with_width(16),
                widget::text_input(
                    tr(
                        &self.ui_lang,
                        "Leave blank if none",
                        "اتركه فارغًا إن لم يوجد"
                    ),
                    java_override,
                )
                .size(13)
                .padding([7, 10])
                .font(FONT_MONO)
                .on_input(|t| EditInstanceMessage::JavaOverride(t).into())
            ]
            .push_maybe((!java_override.trim().is_empty()).then_some(
                button_with_icon(icons::close_s(10), "", 13)
                    .padding([8, 11])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(EditInstanceMessage::JavaOverride(String::new()).into()),
            ))
            .push(
                button_with_icon(icons::folder_s(14), "", 13)
                    .padding([7, 11])
                    .style(LauncherTheme::style_button_glass)
                    .on_press(Message::EditInstance(
                        EditInstanceMessage::BrowseJavaOverride
                    ))
            )
            .spacing(6)
        ]
        .spacing(8)
    }

    fn item_custom_jar<'a>(&'a self, jar_choices: Option<&'a CustomJarState>) -> Column<'a> {
        let picker: Element = if let Some(choices) = jar_choices {
            widget::pick_list(
                choices.choices.as_slice(),
                Some(
                    self.config
                        .custom_jar
                        .as_ref()
                        .map_or_else(|| NONE_JAR_NAME.to_owned(), |n| n.name.clone()),
                ),
                |t| EditInstanceMessage::CustomJarPathChanged(t).into(),
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .padding([6, 12])
            .into()
        } else {
            widget::text(tr(&self.ui_lang, "Loading...", "جارٍ التحميل..."))
                .shaping(widget::text::Shaping::Advanced)
                .into()
        };

        column![
            row![
                widget::text(tr(&self.ui_lang, "Custom JAR File", "ملف JAR مخصص"))
                    .size(16)
                    .style(|t: &LauncherTheme| t.style_text(Color::White))
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
                picker
            ]
            .align_y(Alignment::Center),
            widget::text(tr(
                &self.ui_lang,
                JARMOD_DIALOG,
                "لاستبدال ملف JAR الخاص بماين كرافت، لا الإضافة إليه.\nلتعديل JAR الحالي استخدم «المودات ← باتشات Jarmod»",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::Space::with_height(6),
            widget::text(tr(&self.ui_lang, "Main Class:", "الفئة الرئيسية:"))
                .size(14)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            widget::radio(
                tr(&self.ui_lang, "Default", "الافتراضي"),
                None,
                Some(self.main_class_mode),
                |t| EditInstanceMessage::SetMainClass(t, None).into()
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .size(14)
            .text_size(13),
            widget::radio(
                tr(
                    &self.ui_lang,
                    "Safe Mode (might fix crashes?)",
                    "الوضع الآمن (قد يصلح الأعطال؟)",
                ),
                Some(MainClassMode::SafeFallback),
                Some(self.main_class_mode),
                |t| EditInstanceMessage::SetMainClass(t, None).into()
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .size(14)
            .text_size(13),
            row![
                widget::radio(
                    tr(&self.ui_lang, "Custom", "مخصص"),
                    Some(MainClassMode::Custom),
                    Some(self.main_class_mode),
                    |t| EditInstanceMessage::SetMainClass(t, Some(String::new())).into()
                )
                .text_shaping(widget::text::Shaping::Advanced)
                .size(14)
                .text_size(13)
            ]
            .push_maybe(
                (self.main_class_mode == Some(MainClassMode::Custom)).then_some(
                    widget::text_input(
                        tr(&self.ui_lang, "Enter main class...", "أدخل الفئة الرئيسية..."),
                        self.config
                            .main_class_override
                            .as_deref()
                            .unwrap_or_default()
                    )
                    .padding([6, 10])
                    .on_input(|t| Message::EditInstance(EditInstanceMessage::SetMainClass(
                        Some(MainClassMode::Custom),
                        Some(t)
                    )))
                    .font(FONT_MONO)
                    .size(13)
                )
            )
            .align_y(Alignment::Center)
            .spacing(10),
        ]
        .spacing(7)
    }
}

fn item_footer(lang: &str, kind: InstanceKind) -> widget::Column<'static, Message, LauncherTheme> {
    match kind {
        InstanceKind::Client => column![
            widget::text(tr(lang, "Maintenance & Danger Zone", "الصيانة والإجراءات الحساسة"))
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            row![
                widget::container(
                    row![
                        button_with_icon(
                            icons::version_download_s(14),
                            tr(lang, "Reinstall Libraries", "إعادة تثبيت المكتبات"),
                            13,
                        )
                        .padding([8, 14])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(Message::EditInstance(
                            EditInstanceMessage::ReinstallLibraries
                        )),
                        button_with_icon(
                            icons::version_download_s(14),
                            tr(lang, "Update Assets", "تحديث الموارد"),
                            13,
                        )
                        .padding([8, 14])
                        .style(LauncherTheme::style_button_glass)
                        .on_press(EditInstanceMessage::UpdateAssets.into()),
                    ]
                    .spacing(10)
                    .wrap()
                )
                .width(Length::Fill),
                button_with_icon(icons::bin_s(14), tr(lang, "Delete Instance", "حذف النسخة"), 14)
                    .padding([8, 16])
                    .style(LauncherTheme::style_button_danger)
                    .on_press(Message::DeleteInstanceMenu),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(12),
        InstanceKind::Server => column![
            widget::text(tr(lang, "Danger Zone", "إجراءات حساسة"))
                .size(16)
                .style(|t: &LauncherTheme| t.style_text(Color::White))
                .shaping(widget::text::Shaping::Advanced),
            button_with_icon(icons::bin_s(14), tr(lang, "Delete Server", "حذف السيرفر"), 14)
                .padding([8, 16])
                .style(LauncherTheme::style_button_danger)
                .on_press(Message::DeleteInstanceMenu),
        ]
        .spacing(12),
    }
}

pub fn resolution_dialog<'a>(
    lang: &'a str,
    global_settings: Option<&GlobalSettings>,
    width: impl Fn(String) -> Message + 'a,
    height: impl Fn(String) -> Message + 'a,
) -> Column<'a> {
    let cur_w = global_settings.and_then(|n| n.window_width);
    let cur_h = global_settings.and_then(|n| n.window_height);

    let presets: &[(&str, Option<u32>, Option<u32>)] = &[
        (tr(lang, "Default", "افتراضي"), None, None),
        ("1280×720", Some(1280), Some(720)),
        ("1366×768", Some(1366), Some(768)),
        ("1920×1080", Some(1920), Some(1080)),
        ("2560×1440", Some(2560), Some(1440)),
    ];

    let preset_pills = widget::row(presets.iter().map(|(label, pw, ph)| {
        let active = cur_w == *pw && cur_h == *ph;
        let w_str = pw.map_or(String::new(), |v| v.to_string());
        let h_str = ph.map_or(String::new(), |v| v.to_string());
        let msg = Message::Multiple(vec![width(w_str), height(h_str)]);
        widget::button(
            widget::text(*label)
                .size(11)
                .shaping(widget::text::Shaping::Advanced),
        )
        .padding([5, 10])
        .style(move |t: &LauncherTheme, s| t.style_button_pill(s, active))
        .on_press(msg)
        .into()
    }))
    .spacing(6)
    .wrap();

    column![
        widget::text(tr(lang, "Custom Game Window Size (px)", "حجم نافذة اللعبة المخصص (بكسل)"))
            .size(16)
            .style(|t: &LauncherTheme| t.style_text(Color::White))
            .shaping(widget::text::Shaping::Advanced),
        widget::text(tr(
            lang,
            RES_DIALOG,
            "(اتركه فارغًا للافتراضي أو اختر دقّة جاهزة بالأسفل)",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
        preset_pills,
        row![
            widget::text(tr(lang, "Width:", "العرض:"))
                .size(13)
                .shaping(widget::text::Shaping::Advanced),
            widget::text_input(
                "854",
                &cur_w.map_or(String::new(), |w| w.to_string())
            )
            .padding([6, 10])
            .size(13)
            .font(FONT_MONO)
            .on_input(width)
            .width(100),
            widget::text(tr(lang, "Height:", "الارتفاع:"))
                .size(13)
                .shaping(widget::text::Shaping::Advanced),
            widget::text_input(
                "480",
                &cur_h.map_or(String::new(), |h| h.to_string())
            )
            .padding([6, 10])
            .size(13)
            .font(FONT_MONO)
            .on_input(height)
            .width(100),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .wrap(),
    ]
    .spacing(8)
}

pub fn get_args_list<'a>(
    lang: &'a str,
    args: Option<&[String]>,
    msg: impl Fn(ListMessage) -> Message + Clone + 'static,
) -> Element<'a> {
    fn opt(icon: widget::Text<'_, LauncherTheme>) -> widget::Button<'_, Message, LauncherTheme> {
        widget::button(icon)
            .padding([6, 9])
            .style(LauncherTheme::style_button_glass)
    }

    const ITEM_SIZE: u16 = 10;

    let args = args.unwrap_or_default();

    widget::Column::new()
        .push_maybe(
            (!args.is_empty()).then_some(
                widget::column(args.iter().enumerate().map(|(i, arg)| {
                    row![
                        opt(icons::bin_s(ITEM_SIZE)).on_press(msg(ListMessage::Delete(i))),
                        opt(icons::arrow_up_s(ITEM_SIZE)).on_press(msg(ListMessage::ShiftUp(i))),
                        opt(icons::arrow_down_s(ITEM_SIZE))
                            .on_press(msg(ListMessage::ShiftDown(i))),
                        widget::text_input(tr(lang, "Enter argument...", "أدخل وسيطًا..."), arg)
                            .padding([6, 10])
                            .size(ITEM_SIZE + 3)
                            .font(FONT_MONO)
                            .on_input({
                                let msg = msg.clone();
                                move |n| msg(ListMessage::Edit(n, i))
                            })
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .into()
                }))
                .spacing(6),
            ),
        )
        .push(row![get_args_list_add_button(lang, msg)].spacing(10))
        .spacing(8)
        .width(Length::Fill)
        .into()
}

pub fn args_split_by_space<'a>(
    lang: &'a str,
    split: bool,
) -> widget::Checkbox<'a, Message, LauncherTheme> {
    widget::checkbox(
        tr(lang, "Split arguments by spaces", "تقسيم الوسائط بالمسافات"),
        split,
    )
    .text_shaping(widget::text::Shaping::Advanced)
    .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
    .size(14)
    .text_size(12)
    .on_toggle(|t| EditInstanceMessage::ToggleSplitArg(t).into())
}

fn get_args_list_add_button<'a>(
    lang: &'a str,
    msg: impl Fn(ListMessage) -> Message + Clone + 'static,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(
        row![
            icons::new_s(12),
            widget::text(tr(lang, "Add", "إضافة"))
                .size(13)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .spacing(8),
    )
    .padding([6, 14])
    .style(LauncherTheme::style_button_glass)
    .on_press(msg(ListMessage::Add))
}
