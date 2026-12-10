use iced::{
    Alignment,
    widget::{self, column, row},
};

use crate::{
    config::LauncherConfig,
    menu_renderer::{
        Column, checkered_list, get_mode_selector, settings::get_theme_selector, tr, tsubtitle,
    },
    state::{LauncherSettingsMessage, MenuLauncherSettings, Message},
    stylesheet::{styles::LauncherTheme, widgets::StyleButton},
};

const SETTING_WIDTH: u16 = 180;

impl MenuLauncherSettings {
    pub(super) fn view_ui_tab<'a>(&'a self, config: &'a LauncherConfig) -> Column<'a> {
        let lang: &'static str = if config.c_language() == "ar" {
            "ar"
        } else {
            "en"
        };

        let ui_scale_apply = row![
            widget::horizontal_space(),
            widget::button(widget::text(tr(lang, "Apply", "تطبيق")).size(12))
                .padding([1.8, 5.0])
                .on_press(LauncherSettingsMessage::UiScaleApply.into())
        ];

        let idle_fps = config.c_idle_fps();

        checkered_list([
            column![
                widget::text(tr(lang, "User Interface", "واجهة المستخدم"))
                    .size(20)
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Switch light/dark mode and color themes. Dragon Ember is the DragonLauncher default; try Jade Dragon, Obsidian Cyan, Void Violet or Blood Moon for distinctive dark looks.",
                    "بدّل بين الوضع الفاتح/الداكن وثيمات الألوان. «جمرة التنين» هو الافتراضي؛ جرّب يشـم التنين أو سماوي الأوبسيديان أو بنفسجي الفراغ أو قمر الدم لمظهر داكن مميز.",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            ],

            column![
                row![
                    widget::text(tr(lang, "Mode: ", "الوضع: "))
                        .shaping(widget::text::Shaping::Advanced),
                    get_mode_selector(config)
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                widget::Space::with_height(5),
                row![
                    widget::text(tr(lang, "Theme:", "المظهر:"))
                        .shaping(widget::text::Shaping::Advanced),
                    get_theme_selector(lang).wrap()
                ]
                .spacing(5),
                widget::text(tr(
                    lang,
                    "Each theme button previews its own colors. Switching to Arabic also mirrors the layout (sidebar on the right).",
                    "كل زر ثيم يعاين ألوانه الخاصة. التبديل إلى العربية يعكس التخطيط أيضًا (الشريط الجانبي يمينًا).",
                ))
                .size(11)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                row![
                    widget::text(tr(lang, "Language:", "اللغة:"))
                        .shaping(widget::text::Shaping::Advanced),
                    widget::button(widget::text("English").size(13))
                        .padding([2, 4])
                        .style(move |t: &LauncherTheme, s| {
                            t.style_button(
                                s,
                                if lang == "ar" {
                                    StyleButton::RoundDark
                                } else {
                                    StyleButton::Round
                                },
                            )
                        })
                        .on_press(
                            LauncherSettingsMessage::LanguagePicked("en".to_owned()).into()
                        ),
                    widget::button(
                        widget::text("العربية")
                            .size(13)
                            .shaping(widget::text::Shaping::Advanced)
                    )
                    .padding([2, 4])
                    .style(move |t: &LauncherTheme, s| {
                        t.style_button(
                            s,
                            if lang == "ar" {
                                StyleButton::Round
                            } else {
                                StyleButton::RoundDark
                            },
                        )
                    })
                    .on_press(
                        LauncherSettingsMessage::LanguagePicked("ar".to_owned()).into()
                    ),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            ]
            .spacing(5),
            column![row![
                row![widget::text(format!(
                    "{} ({:.2}x)  ",
                    tr(lang, "UI Scale", "مقياس الواجهة"),
                    self.temp_scale
                ))
                .size(15)
                .shaping(widget::text::Shaping::Advanced)]
                    .push_maybe(
                        ((self.temp_scale - config.ui_scale.unwrap_or(1.0)).abs() > 0.01)
                            .then_some(ui_scale_apply)
                    )
                    .align_y(Alignment::Center).width(SETTING_WIDTH),
                widget::slider(
                    0.5..=3.0,
                    self.temp_scale,
                    |n| LauncherSettingsMessage::UiScale(n).into()
                ).step(0.1),
            ]
            .align_y(Alignment::Center)
            .spacing(5)],

            get_ui_opacity(config),

            column![
                // TODO: This requires launcher restart
                // widget::checkbox("Custom Window Decorations", !config.c_window_decorations()).on_toggle(|n| {
                //     LauncherSettingsMessage::ToggleWindowDecorations(n).into()
                // }),
                // widget::text("Use custom window borders and close/minimize/maximize buttons").size(12),
                // widget::Space::with_height(5),

                widget::checkbox(tr(lang, "Antialiasing (UI) - Requires Restart", "تنعيم الحواف (الواجهة) - يتطلب إعادة تشغيل"), config.ui_antialiasing.unwrap_or(true))
                    .on_toggle(|n| LauncherSettingsMessage::ToggleAntialiasing(n).into()),
                widget::text(tr(
                    lang,
                    "Makes text/menus crisper. Also nudges the launcher into using your dedicated GPU for the User Interface",
                    "يجعل النصوص والقوائم أوضح. ويدفع اللانشر لاستخدام كرت الشاشة المخصص للواجهة أيضًا",
                ))
                    .size(12).style(tsubtitle).shaping(widget::text::Shaping::Advanced),
                widget::Space::with_height(5),

                widget::checkbox(tr(lang, "Remember window size", "تذكّر حجم النافذة"), config.window.as_ref().is_none_or(|n| n.save_window_size))
                    .on_toggle(|n| LauncherSettingsMessage::ToggleWindowSize(n).into()),
                widget::Space::with_height(5),
                widget::checkbox(tr(lang, "Remember last selected instance", "تذكّر آخر نسخة مختارة"), config.persistent.clone().unwrap_or_default().selected_remembered)
                    .on_toggle(|n| LauncherSettingsMessage::ToggleInstanceRemembering(n).into()),
            ]
            .spacing(5),

            column![
                row![
                    widget::text(format!(
                        "{} ({idle_fps})",
                        tr(lang, "UI Idle FPS", "إطارات الواجهة عند الخمول")
                    ))
                        .size(15)
                        .width(SETTING_WIDTH)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::slider(2.0..=20.0, idle_fps as f64, |n| LauncherSettingsMessage::UiIdleFps(n).into())
                        .step(1.0)
                        .shift_step(1.0),
                ]
                .align_y(Alignment::Center)
                .spacing(5),
                widget::text(tr(
                    lang,
                    "(Default: 3) Reduces resource usage when launcher is idle.\nOnly increase if progress bars stutter or \"not responding\" dialogs show",
                    "(الافتراضي: 3) يقلل استهلاك الموارد عند خمول اللانشر.\nزدها فقط إذا تقطّعت أشرطة التقدم أو ظهرت نوافذ «غير مستجيب»",
                )).size(12).style(tsubtitle).shaping(widget::text::Shaping::Advanced),
            ].spacing(5)
        ])
    }
}

fn get_ui_opacity(config: &LauncherConfig) -> widget::Column<'static, Message, LauncherTheme> {
    let ui_opacity = config.c_ui_opacity();
    let lang = config.c_language();
    let t = |t: &'static str| {
        widget::text(t)
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced)
    };

    column![
        row![
            widget::text(format!(
                "{} ({ui_opacity:.2}x)",
                tr(lang, "Window Opacity", "شفافية النافذة")
            ))
            .width(SETTING_WIDTH)
            .size(15)
            .shaping(widget::text::Shaping::Advanced),
            widget::slider(0.5..=1.0, ui_opacity, |n| {
                LauncherSettingsMessage::UiOpacity(n).into()
            })
            .step(0.1f32)
        ]
        .spacing(5)
        .align_y(Alignment::Center),
        t(tr(
            lang,
            "Window background transparency\n(May not work on all systems/GPUs)",
            "شفافية خلفية النافذة\n(قد لا تعمل على كل الأنظمة/كرت الشاشات)",
        )),
        t(tr(
            lang,
            "0.5 (translucent) ..  1.0 (opaque)",
            "0.5 (شفاف جزئيًا) ..  1.0 (معتم)"
        )),
    ]
    .spacing(5)
}
