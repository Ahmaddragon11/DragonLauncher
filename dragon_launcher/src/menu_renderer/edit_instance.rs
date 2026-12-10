use crate::{
    icons,
    menu_renderer::{
        Column, FONT_MONO, INSTANCE_ICON_CHOICES, button_with_icon, checkered_list,
        instance_icon_handle, instance_icon_id, instance_skin_path, settings::PREFIX_EXPLANATION,
        tr, tsubtitle,
    },
    state::{
        CustomJarState, EditInstanceMessage, ListMessage, MenuEditInstance, Message, NONE_JAR_NAME,
    },
    stylesheet::{color::Color, styles::LauncherTheme, widgets::StyleButton},
};
use iced::{
    Alignment, Length,
    widget::{self, column, row},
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
            column![
                widget::text(match selected_instance.kind {
                    InstanceKind::Client => tr(&self.ui_lang, "Edit Instance", "تعديل النسخة"),
                    InstanceKind::Server => tr(&self.ui_lang, "Edit Server", "تعديل السيرفر"),
                })
                .size(20)
                .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    &self.ui_lang,
                    "Settings below apply to this instance only and are saved automatically.",
                    "الإعدادات التالية تنطبق على هذه النسخة فقط وتُحفظ تلقائيًا.",
                ))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
            ],
            self.item_rename(selected_instance),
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
                        widget::Space::with_height(5),
                        widget::checkbox(
                            tr(
                                &self.ui_lang,
                                "DEBUG: Enable log system (recommended)",
                                "DEBUG: تفعيل نظام السجلات (موصى به)",
                            ),
                            self.config.enable_logger.unwrap_or(true)
                        )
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
                    .spacing(5),
                ]
                .spacing(20),
                // TODO: Add option to edit server.properties in user-friendly way
                InstanceKind::Server => column![widget::button(
                    widget::text(tr(
                        &self.ui_lang,
                        "Edit server.properties",
                        "تعديل server.properties",
                    ))
                    .size(14)
                    .shaping(widget::text::Shaping::Advanced)
                )
                .on_press(Message::CoreOpenPath(
                    selected_instance
                        .get_dot_minecraft_path()
                        .join("server.properties"),
                ))],
            },
            self.item_args(),
            self.item_java_override(),
            self.item_custom_jar(jar_choices),
            item_footer(&self.ui_lang, selected_instance.kind),
        ]))
        .style(LauncherTheme::style_scrollable_flat_extra_dark)
        .spacing(1)
        .into()
    }

    fn item_rename(&self, selected_instance: &Instance) -> Column<'_> {
        column![
            row![
                widget::text(selected_instance.get_name().to_owned())
                    .size(20)
                    .font(FONT_MONO)
            ]
            .push_maybe(
                (!self.state_rename.is_editing).then_some(
                    widget::button(
                        icons::edit_s(12).style(|t: &LauncherTheme| t.style_text(Color::Mid))
                    )
                    .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatDark))
                    .on_press(EditInstanceMessage::RenameToggle.into())
                )
            )
            .spacing(5),
            widget::text(format!(
                "{} {}",
                self.config.mod_type,
                if selected_instance.is_server() {
                    tr(&self.ui_lang, "Server", "سيرفر")
                } else {
                    tr(&self.ui_lang, "Client", "عميل")
                }
            ))
            .shaping(widget::text::Shaping::Advanced)
            .style(|t: &LauncherTheme| t.style_text(Color::Mid))
            .size(14),
        ]
        .width(Length::Fill)
        .spacing(5)
        .push_maybe(
            self.state_rename.is_editing.then_some(
                column![
                    widget::Space::with_height(1),
                    widget::text_input(
                        if selected_instance.is_server() {
                            tr(&self.ui_lang, "Rename Server", "إعادة تسمية السيرفر")
                        } else {
                            tr(&self.ui_lang, "Rename Instance", "إعادة تسمية النسخة")
                        },
                        &self.state_rename.name,
                    )
                    .on_input(|n| EditInstanceMessage::RenameEdit(n).into()),
                    row![
                        widget::button(
                            widget::text(tr(&self.ui_lang, "Rename", "إعادة تسمية")).size(12)
                        )
                        .on_press(EditInstanceMessage::RenameApply.into()),
                        widget::button(widget::text(tr(&self.ui_lang, "Cancel", "إلغاء")).size(12))
                            .on_press(EditInstanceMessage::RenameToggle.into())
                    ]
                    .spacing(5)
                ]
                .spacing(5),
            ),
        )
    }

    fn item_instance_icon(&self, selected_instance: &Instance) -> Column<'_> {
        let current = instance_icon_id(selected_instance);
        let no_icon_selected = current.is_none();

        column![
            widget::text(tr(&self.ui_lang, "Instance icon", "أيقونة النسخة"))
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                &self.ui_lang,
                "Pick a ready-made Minecraft block icon for this instance.",
                "اختر أيقونة بلوك جاهزة لهذه النسخة.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::row(
                std::iter::once(
                    widget::button(widget::text(tr(&self.ui_lang, "None", "بدون")).size(12))
                        .padding([4, 8])
                        .style(move |t: &LauncherTheme, s| {
                            t.style_button(
                                s,
                                if no_icon_selected {
                                    StyleButton::Round
                                } else {
                                    StyleButton::RoundDark
                                },
                            )
                        })
                        .on_press(EditInstanceMessage::SetInstanceIcon(None).into())
                        .into(),
                )
                .chain(INSTANCE_ICON_CHOICES.iter().map(|(id, label)| {
                    let is_selected = current.as_deref() == Some(*id);
                    widget::button(
                        column![
                            widget::image(instance_icon_handle(id).unwrap()).width(48),
                            widget::text(tr(
                                &self.ui_lang,
                                label,
                                match *id {
                                    "edition_java" => "نسخة جافا",
                                    "edition_vanilla" => "إصدار رسمي",
                                    "edition_modded" => "مودات (Fabric/Forge)",
                                    "edition_modpack" => "حزمة مودات",
                                    "edition_server" => "سيرفر",
                                    "edition_survival" => "عالم بقاء",
                                    "edition_performance" => "أداء عالٍ",
                                    "grass" => "بلوك عشب",
                                    "dirt" => "تراب",
                                    "stone" => "حجر",
                                    "cobblestone" => "حجر مرصوف",
                                    "diamond_ore" => "خام ألماس",
                                    "glowstone" => "حجر مضيء",
                                    "crafting" => "طاولة صياغة",
                                    "bookshelf" => "رف كتب",
                                    "creeper" => "كريبر",
                                    "pumpkin" => "يقطين",
                                    "chest" => "صندوق",
                                    _ => *label,
                                },
                            ))
                            .size(9)
                            .shaping(widget::text::Shaping::Advanced),
                        ]
                        .spacing(3)
                        .align_x(Alignment::Center),
                    )
                    .padding(4)
                    .style(move |t: &LauncherTheme, s| {
                        t.style_button(
                            s,
                            if is_selected {
                                StyleButton::Round
                            } else {
                                StyleButton::RoundDark
                            },
                        )
                    })
                    .on_press(EditInstanceMessage::SetInstanceIcon(Some((*id).to_owned())).into())
                    .into()
                })),
            )
            .spacing(5)
            .wrap(),
            widget::text(tr(
                &self.ui_lang,
                "The icon appears in the sidebar and on the Play screen.",
                "تظهر الأيقونة في الشريط الجانبي وشاشة اللعب.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(5)
        .width(Length::Fill)
    }

    fn item_skin(&self, selected_instance: &Instance) -> Column<'_> {
        let skin_path = instance_skin_path(&selected_instance.get_instance_path());
        let has_skin = skin_path.exists();

        let skin_preview: Element<'_> = if has_skin {
            widget::image(widget::image::Handle::from_path(skin_path))
                .height(72)
                .into()
        } else {
            widget::text(tr(
                &self.ui_lang,
                "No custom skin saved for this instance.",
                "لا يوجد سكن مخصص محفوظ لهذه النسخة.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced)
            .into()
        };

        column![
            widget::text(tr(&self.ui_lang, "Player skin", "سكن اللاعب"))
                .shaping(widget::text::Shaping::Advanced),
            skin_preview,
            widget::text(tr(
                &self.ui_lang,
                "Saved per instance. To wear it in-game, use a skin-supporting setup/mod (e.g. CustomSkinLoader) in Mods.",
                "يُحفظ لكل نسخة. لارتدائه داخل اللعبة استخدم إعدادًا/مودًا داعمًا للسكنات (مثل CustomSkinLoader) من المودات.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            row![
                button_with_icon(
                    icons::edit_s(12),
                    tr(&self.ui_lang, "Choose Skin...", "اختيار سكن..."),
                    13,
                )
                    .on_press(EditInstanceMessage::PickSkin.into()),
            ]
            .spacing(5),
        ]
        .spacing(5)
        .width(Length::Fill)
        .push_maybe(
            has_skin.then_some(
                button_with_icon(
                    icons::bin_s(12),
                    tr(&self.ui_lang, "Remove Skin", "حذف السكن"),
                    13,
                )
                    .on_press(EditInstanceMessage::RemoveSkin.into()),
            ),
        )
    }

    fn item_args(&self) -> Column<'_> {
        let current_mode = self.config.global_java_args_enable.unwrap_or(true);
        let prefix_mode = self.config.pre_launch_prefix_mode.unwrap_or_default();

        let sp = || widget::Space::with_height(5);

        column![
            row![
                widget::text(tr(&self.ui_lang, "Java arguments:", "وسائط Java:"))
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
                widget::checkbox(
                    tr(
                        &self.ui_lang,
                        "Use global arguments",
                        "استخدام الوسائط العالمية"
                    ),
                    current_mode,
                )
                .on_toggle(|t| EditInstanceMessage::JavaArgsModeChanged(t).into())
                .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
                .size(12)
                .text_size(12)
            ]
            .align_y(Alignment::Center),
            get_args_list(&self.ui_lang, self.config.java_args.as_deref(), |n| {
                Message::EditInstance(EditInstanceMessage::JavaArgs(n))
            }),
            sp(),
            widget::text(tr(&self.ui_lang, "Game arguments:", "وسائط اللعبة:"))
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
        .spacing(7)
        .width(Length::Fill)
    }

    fn item_args_prefix(&self, prefix_mode: PreLaunchPrefixMode) -> Column<'_> {
        let checkbox = widget::checkbox(
            tr(
                &self.ui_lang,
                "Use global prefix",
                "استخدام البادئة العالمية",
            ),
            !prefix_mode.is_disabled(),
        )
        .on_toggle(|t| {
            EditInstanceMessage::PreLaunchPrefixModeChanged(if t {
                PreLaunchPrefixMode::default()
            } else {
                PreLaunchPrefixMode::Disable
            })
            .into()
        })
        .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
        .size(12)
        .text_size(12);

        column![
            row![
                widget::text(tr(
                    &self.ui_lang,
                    "Pre-launch prefix:",
                    "البادئة قبل التشغيل:"
                ))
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
                            widget::radio(n.get_description(), *n, Some(prefix_mode), |n| {
                                Message::EditInstance(
                                    EditInstanceMessage::PreLaunchPrefixModeChanged(n),
                                )
                            })
                            .style(|t: &LauncherTheme, s| t.style_radio(s, Color::SecondLight))
                            .size(10)
                            .text_size(10)
                            .into()
                        }),
                    )
                    .spacing(1),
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
            widget::text(tr(&self.ui_lang, "Environment variables:", "متغيرات البيئة:"))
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
                "Format: KEY=VALUE (e.g., JAVA_OPTS=-Xmx2G)\nThese will be set when launching the instance",
                "الصيغة: KEY=VALUE (مثال: JAVA_OPTS=-Xmx2G)\nتُعيَّن عند تشغيل النسخة",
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
        // total RAM of system
        let total_memory_bytes = self
            .state_ram
            .system
            .as_ref()
            .map_or(DEFAULT_MAX_MEMORY, sysinfo::System::total_memory);
        let total_memory_mb = total_memory_bytes as f32 / 1024_f32.powf(2.0);
        let mem_max_in_twos_exponent: f32 = total_memory_mb.ln().max(256_f32.ln()) / 2_f32.ln();
        let mem_warning_threshold = ((total_memory_mb) * 0.7) as usize; // 70%

        column![
            widget::text(tr(&self.ui_lang, "Allocated memory", "الذاكرة المخصصة"))
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                &self.ui_lang,
                "Normal Minecraft: 2-3 GB\nOld versions: 512 MB - 1 GB\nHeavy modpacks / High settings: 4-8 GB+",
                "ماين كرافت العادية: 2-3 GB\nالإصدارات القديمة: 512 MB - 1 GB\nحزم ثقيلة / إعدادات عالية: 4-8 GB+",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::Space::with_height(5),
            row![
                widget::text(&self.state_ram.slider_text),
                widget::slider(
                    MEM_256_MB_IN_TWOS_EXPONENT..=mem_max_in_twos_exponent,
                    self.state_ram.slider_value,
                    |n| EditInstanceMessage::MemoryChanged(n).into()
                )
                .step(0.1f32),
            ]
            .align_y(Alignment::Center)
            .spacing(10),
            row![
                widget::text(tr(&self.ui_lang, "Performance presets:", "بريسيتات الأداء:"))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::button(widget::text(tr(&self.ui_lang, "Low (2 GB)", "منخفض (2 GB)")).size(12))
                    .padding([3, 8])
                    .on_press(EditInstanceMessage::PerformancePreset("low".to_owned()).into()),
                widget::button(widget::text(tr(&self.ui_lang, "Balanced (4 GB)", "متوازن (4 GB)")).size(12))
                    .padding([3, 8])
                    .on_press(
                        EditInstanceMessage::PerformancePreset("balanced".to_owned()).into()
                    ),
                widget::button(widget::text(tr(&self.ui_lang, "High (50% RAM)", "عالٍ (50% رام)")).size(12))
                    .padding([3, 8])
                    .on_press(EditInstanceMessage::PerformancePreset("high".to_owned()).into()),
            ]
            .spacing(5)
            .align_y(Alignment::Center)
            .wrap(),
            widget::text(tr(
                &self.ui_lang,
                "Presets set allocated RAM and recommended GC flags for this instance.",
                "البريسيتات تعيّن رام مخصص وأعلام GC موصى بها لهذه النسخة.",
            ))
            .size(11)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::Space::with_height(5),
            row![
                widget::text(tr(&self.ui_lang, "Or enter directly:", "أو أدخل مباشرة:"))
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                widget::text_input("2048", &self.state_ram.memory_input)
                    .on_input(|n| EditInstanceMessage::MemoryInputChanged(n).into())
                    .width(64)
                    .size(12),
                widget::text("MB").size(12).style(tsubtitle),
            ]
            .align_y(Alignment::Center)
            .spacing(5)
        ]
        .push_maybe(
            (self.config.ram_in_mb > mem_warning_threshold).then_some(
                widget::text(tr(
                    &self.ui_lang,
                    "Warning: Very high RAM allocated! (More than 70% of total)\nYour system may struggle.",
                    "تحذير: رام مخصص عالٍ جدًا! (أكثر من 70% من الكل)\nقد يعاني نظامك.",
                ))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            ),
        )
        .spacing(5)
    }

    fn item_performance(&self) -> Column<'_> {
        let profile = self.config.performance_profile;

        column![
            widget::text(tr(&self.ui_lang, "Performance", "الأداء"))
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                &self.ui_lang,
                "Preset JVM/G1GC flags and options.txt tweaks for this instance.\n\
                 Your own Java arguments always win on conflicts, and Default changes nothing.",
                "أعلام JVM/G1GC جاهزة وتعديلات options.txt لهذه النسخة.\n\
                 وسائط Java الخاصة بك تسبق دائمًا عند التعارض، والافتراضي لا يغيّر شيئًا.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::column(PerformanceProfile::ALL.iter().map(|n| {
                widget::radio(n.get_description(), *n, Some(profile), |n| {
                    EditInstanceMessage::PerformanceProfileChanged(n).into()
                })
                .style(|t: &LauncherTheme, s| t.style_radio(s, Color::SecondLight))
                .size(12)
                .text_size(12)
                .into()
            }),)
            .spacing(2),
            widget::text(profile.get_details())
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            widget::checkbox(
                tr(
                    &self.ui_lang,
                    "Apply JVM preset at launch",
                    "تطبيق بريسيت JVM عند التشغيل",
                ),
                self.config.performance_jvm_preset_enabled.unwrap_or(true),
            )
            .on_toggle(|t| EditInstanceMessage::PerformanceJvmPresetToggle(t).into())
            .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
            .size(12)
            .text_size(12),
            widget::checkbox(
                tr(
                    &self.ui_lang,
                    "Apply options.txt tweaks at launch (client only)",
                    "تطبيق تعديلات options.txt عند التشغيل (للعميل فقط)",
                ),
                self.config.performance_options_txt_enabled.unwrap_or(true),
            )
            .on_toggle(|t| EditInstanceMessage::PerformanceOptionsTxtToggle(t).into())
            .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
            .size(12)
            .text_size(12),
            widget::checkbox(
                tr(
                    &self.ui_lang,
                    "Disable animations/effects (deep tweaks, client only)",
                    "إيقاف الرسوم المتحركة والمؤثرات (تعديلات عميقة، للعميل فقط)",
                ),
                self.config
                    .performance_deep_tweaks_enabled
                    .unwrap_or_else(|| profile.deep_tweaks_by_default()),
            )
            .on_toggle(|t| EditInstanceMessage::PerformanceDeepTweaksToggle(t).into())
            .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
            .size(12)
            .text_size(12),
            widget::text(tr(
                &self.ui_lang,
                "Deep tweaks: view bobbing off, FOV/screen effect scales at 0, minimal \
                 particles, smooth lighting/entity shadows/clouds/ambient occlusion off, \
                 VSync off. On by default only for Extreme performance; enable it on any \
                 non-Default profile to opt in. Vanilla has no single 'disable all \
                 animations' switch - hand/item animations still play without mods.",
                "التعديلات العميقة: إيقاف اهتزاز العرض، مقاييس تأثيرات FOV/الشاشة عند 0، \
                 جسيمات عند الحد الأدنى، إيقاف الإضاءة الناعمة/ظلال الكيانات/السحب/الظل \
                 المحيطي وVSync. مفعّلة افتراضيًا فقط للأداء الأقصى؛ فعّلها على أي بروفايل \
                 غير افتراضي للانضمام. لا يوجد في الفانيليا مفتاح واحد لإيقاف كل الرسوم \
                 المتحركة - رسوم اليد/الأدوات تبقى بدون مودات.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                &self.ui_lang,
                "Toggles only take effect when the profile is not Default.\n\
                 options.txt tweaks are re-applied on every launch, overwriting in-game \
                 changes to patched settings - disable the toggle or pick Default to opt out.",
                "المفاتيح تؤثر فقط عندما لا يكون البروفايل افتراضيًا.\n\
                 تُعاد تعديلات options.txt عند كل تشغيل وتستبدل تغييرات اللعبة للإعدادات \
                 المعدّلة - عطّل الخيار أو اختر الافتراضي للاستثناء.",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
        ]
        .spacing(5)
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
                .text_size(14)
                .size(14)
        }

        let java_override = self.config.java_override.as_deref().unwrap_or_default();
        let java_override_ver = self.config.java_override_version;
        column![
            widget::text(tr(&self.ui_lang, "Java", "جافا"))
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
                    widget::radio(format!("{v}"), v, Some(n), |v| {
                        EditInstanceMessage::JavaOverrideVersion(v).into()
                    })
                    .text_size(13)
                    .size(11)
                    .spacing(4)
                    .into()
                }))
                .spacing(5)
                .wrap()
            }))
            .spacing(16)
            .align_y(Alignment::Center),
            radio(
                tr(&self.ui_lang, "Custom path", "مسار مخصص"),
                true,
                Some(!java_override.trim().is_empty()),
                || EditInstanceMessage::JavaOverride("path/to/java".to_owned()).into() // ugly hack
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
                .size(14)
                .font(FONT_MONO)
                .on_input(|t| EditInstanceMessage::JavaOverride(t).into())
            ]
            .push_maybe(
                (!java_override.trim().is_empty()).then_some(
                    button_with_icon(icons::close_s(9), "", 13)
                        .padding([8.0, 11.0])
                        .on_press(EditInstanceMessage::JavaOverride(String::new()).into()),
                )
            )
            .push(
                button_with_icon(icons::folder_s(14), "", 13)
                    .padding([5, 10])
                    .on_press(Message::EditInstance(
                        EditInstanceMessage::BrowseJavaOverride
                    ))
            )
            .spacing(5)
        ]
        .spacing(5)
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
            .into()
        } else {
            widget::text(tr(&self.ui_lang, "Loading...", "جارٍ التحميل...")).into()
        };

        column![
            row![
                widget::text(tr(&self.ui_lang, "Custom JAR file", "ملف JAR مخصص"))
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
                picker
            ]
                .align_y(Alignment::Center),
            widget::text(tr(
                &self.ui_lang,
                JARMOD_DIALOG,
                "لـ*استبدال* JAR ماين كرافت، لا الإضافة إليه.\nلتصحيح JAR الحالي استخدم 'المودات←Jarmod Patches'",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::Space::with_height(10),
            widget::text(tr(&self.ui_lang, "Main Class:", "الفئة الرئيسية:"))
                .shaping(widget::text::Shaping::Advanced),
            widget::radio(
                tr(&self.ui_lang, "Default", "الافتراضي"),
                None,
                Some(self.main_class_mode),
                |t| {
                EditInstanceMessage::SetMainClass(t, None).into()
            })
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
            .size(14)
            .text_size(13),
            row![
                widget::radio(
                    tr(&self.ui_lang, "Custom", "مخصص"),
                    Some(MainClassMode::Custom),
                    Some(self.main_class_mode),
                    |t| EditInstanceMessage::SetMainClass(t, Some(String::new())).into()
                )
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
                    .on_input(|t| Message::EditInstance(EditInstanceMessage::SetMainClass(
                        Some(MainClassMode::Custom),
                        Some(t)
                    )))
                    .font(FONT_MONO)
                    .size(13)
                )
            )
            .spacing(10),
        ]
        .spacing(5)
    }
}

fn item_footer(lang: &str, kind: InstanceKind) -> widget::Column<'static, Message, LauncherTheme> {
    match kind {
        InstanceKind::Client => column![
            row![
                button_with_icon(
                    icons::version_download_s(14),
                    tr(lang, "Reinstall Libraries", "إعادة تثبيت المكتبات"),
                    13,
                )
                .padding([4, 8])
                .on_press(Message::EditInstance(
                    EditInstanceMessage::ReinstallLibraries
                )),
                button_with_icon(
                    icons::version_download_s(14),
                    tr(lang, "Update Assets", "تحديث الأصول"),
                    13,
                )
                .padding([4, 8])
                .on_press(EditInstanceMessage::UpdateAssets.into()),
            ]
            .spacing(5)
            .wrap(),
            widget::horizontal_rule(2),
            button_with_icon(icons::bin(), tr(lang, "Delete Instance", "حذف النسخة"), 16)
                .on_press(Message::DeleteInstanceMenu)
        ]
        .spacing(10),
        InstanceKind::Server => {
            column![
                button_with_icon(icons::bin(), tr(lang, "Delete Server", "حذف السيرفر"), 16)
                    .on_press(Message::DeleteInstanceMenu)
            ]
        }
    }
}

pub fn resolution_dialog<'a>(
    lang: &'a str,
    global_settings: Option<&GlobalSettings>,
    width: impl Fn(String) -> Message + 'a,
    height: impl Fn(String) -> Message + 'a,
) -> Column<'a> {
    column![
        widget::text(tr(lang, "Custom Game Window Size (px):", "حجم نافذة اللعبة المخصص (بكسل):"))
            .shaping(widget::text::Shaping::Advanced),
        widget::text(tr(
            lang,
            RES_DIALOG,
            "(اتركه فارغًا للافتراضي)\nدقّات شائعة: 854x480، 1366x768، 1920x1080، 2560x1440، 3840x2160",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
        row![
            widget::text(tr(lang, "Width:", "العرض:"))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            widget::text_input(
                "854",
                &global_settings
                    .and_then(|n| n.window_width)
                    .map_or(String::new(), |w| w.to_string())
            )
            .size(14)
            .on_input(width)
            .width(100),
            widget::text(tr(lang, "Height:", "الارتفاع:"))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            widget::text_input(
                "480",
                &global_settings
                    .and_then(|n| n.window_height)
                    .map_or(String::new(), |h| h.to_string())
            )
            .size(14)
            .on_input(height)
            .width(100),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .wrap(),
    ]
    .spacing(5)
}

pub fn get_args_list<'a>(
    lang: &'a str,
    args: Option<&[String]>,
    msg: impl Fn(ListMessage) -> Message + Clone + 'static,
) -> Element<'a> {
    fn opt(icon: widget::Text<'_, LauncherTheme>) -> widget::Button<'_, Message, LauncherTheme> {
        widget::button(icon)
            .padding([6, 8])
            .style(move |t: &LauncherTheme, s| t.style_button(s, StyleButton::FlatDark))
    }

    const ITEM_SIZE: u16 = 10;

    let args = args.unwrap_or_default();

    widget::Column::new()
        .push_maybe(
            (!args.is_empty()).then_some(widget::column(args.iter().enumerate().map(
                |(i, arg)| {
                    row![
                        opt(icons::bin_s(ITEM_SIZE)).on_press(msg(ListMessage::Delete(i))),
                        opt(icons::arrow_up_s(ITEM_SIZE)).on_press(msg(ListMessage::ShiftUp(i))),
                        opt(icons::arrow_down_s(ITEM_SIZE))
                            .on_press(msg(ListMessage::ShiftDown(i))),
                        widget::text_input(tr(lang, "Enter argument...", "أدخل وسيطًا..."), arg)
                            .size(ITEM_SIZE + 4)
                            .font(FONT_MONO)
                            .on_input({
                                let msg = msg.clone();
                                move |n| msg(ListMessage::Edit(n, i))
                            })
                    ]
                    .align_y(Alignment::Center)
                    .into()
                },
            ))),
        )
        .push(row![get_args_list_add_button(lang, msg)].spacing(10))
        .spacing(5)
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
    .style(|t: &LauncherTheme, s| t.style_checkbox(s, Some(Color::SecondLight)))
    .size(12)
    .text_size(12)
    .on_toggle(|t| EditInstanceMessage::ToggleSplitArg(t).into())
}

fn get_args_list_add_button<'a>(
    lang: &'a str,
    msg: impl Fn(ListMessage) -> Message + Clone + 'static,
) -> widget::Button<'a, Message, LauncherTheme> {
    widget::button(
        row![
            icons::new_s(13),
            widget::text(tr(lang, "Add", "إضافة"))
                .size(13)
                .shaping(widget::text::Shaping::Advanced)
        ]
        .align_y(Alignment::Center)
        .spacing(8)
        .padding([1, 2]),
    )
    .style(move |t: &LauncherTheme, s| t.style_button(s, StyleButton::Round))
    .on_press(msg(ListMessage::Add))
}
