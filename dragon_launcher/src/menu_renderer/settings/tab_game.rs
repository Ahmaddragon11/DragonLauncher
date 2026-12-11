use iced::{
    Length,
    widget::{self, column, row},
};
use ql_core::LAUNCHER_DIR;

use crate::{
    config::{AfterLaunchBehavior, LauncherConfig},
    icons,
    menu_renderer::{
        Column, button_with_icon, checkered_list,
        edit_instance::{args_split_by_space, get_args_list, resolution_dialog},
        settings::PREFIX_EXPLANATION,
        tr, tsubtitle,
    },
    state::{LauncherSettingsMessage, MenuLauncherSettings, Message},
};

impl MenuLauncherSettings {
    pub(super) fn view_game_tab<'a>(&'a self, config: &'a LauncherConfig) -> Column<'a> {
        let lang = config.c_language();
        checkered_list([
            column![row![
                widget::text(tr(lang, "Game", "اللعبة"))
                    .size(20)
                    .width(Length::Fill)
                    .shaping(widget::text::Shaping::Advanced),
                button_with_icon(
                    icons::folder_s(14),
                    tr(lang, "Open Launcher Folder", "فتح مجلد اللانشر"),
                    13,
                )
                .padding([7, 14])
                .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                .on_press_with(|| Message::CoreOpenPath(LAUNCHER_DIR.clone())),
            ]],
            opt_changelog(config),
            opt_after_launch(config),
            opt_resolution(config),
            opt_java_args(config),
            column![
                widget::text(tr(lang, "Global Pre-Launch Prefix:", "البادئة العالمية قبل التشغيل:"))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    PREFIX_EXPLANATION,
                    "أوامر تُضاف قبل أمر تشغيل اللعبة\nمثال: prime-run/gamemoderun/mangohud",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                get_args_list(
                    lang,
                    config
                        .global_settings
                        .as_ref()
                        .and_then(|n| n.pre_launch_prefix.as_deref()),
                    |n| LauncherSettingsMessage::GlobalPreLaunchPrefix(n).into(),
                ),
                args_split_by_space(lang, self.arg_split_by_space),
            ]
            .spacing(10),
            column![
                widget::text(tr(lang, "Global Environment Variables:", "متغيرات البيئة العالمية:"))
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Format: KEY=VALUE (e.g., JAVA_OPTS=-Xmx2G)\nThese will be set when launching any instance",
                    "الصيغة: KEY=VALUE (مثال: JAVA_OPTS=-Xmx2G)\nتُعيَّن عند تشغيل أي نسخة",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                get_args_list(
                    lang,
                    config
                        .global_settings
                        .as_ref()
                        .and_then(|n| n.env_vars.as_deref()),
                    |n| LauncherSettingsMessage::GlobalEnvVars(n).into(),
                ),
            ]
            .spacing(10),
        ])
    }
}

fn opt_java_args(config: &LauncherConfig) -> Column<'_> {
    let lang = config.c_language();
    column![
        widget::text(tr(lang, "Global Java Arguments:", "وسائط Java العالمية:"))
            .shaping(widget::text::Shaping::Advanced),
        get_args_list(lang, config.extra_java_args.as_deref(), |msg| {
            LauncherSettingsMessage::GlobalJavaArgs(msg).into()
        }),
    ]
    .spacing(10)
}

fn opt_resolution(config: &LauncherConfig) -> Column<'_> {
    resolution_dialog(
        config.c_language(),
        config.global_settings.as_ref(),
        |n| LauncherSettingsMessage::DefaultMinecraftWidthChanged(n).into(),
        |n| LauncherSettingsMessage::DefaultMinecraftHeightChanged(n).into(),
    )
}

fn opt_after_launch(config: &LauncherConfig) -> Column<'_> {
    let lang = config.c_language();
    let radio = |beh: AfterLaunchBehavior| {
        let label = match beh {
            AfterLaunchBehavior::DoNothing => tr(lang, "Do nothing", "لا تفعل شيئًا"),
            AfterLaunchBehavior::CloseLauncher => tr(lang, "Close launcher", "إغلاق اللانشر"),
            AfterLaunchBehavior::MinimizeLauncher => tr(lang, "Minimize launcher", "تصغير اللانشر"),
        };
        widget::radio(label, beh, Some(config.c_after_launch_behavior()), |n| {
            LauncherSettingsMessage::AfterLaunchBehaviorChanged(n).into()
        })
        .text_shaping(widget::text::Shaping::Advanced)
        .size(14)
        .text_size(14)
    };

    column![
        row![
            widget::text(tr(lang, "After game opens:", "بعد فتح اللعبة:"))
                .size(14)
                .shaping(widget::text::Shaping::Advanced),
            column![
                radio(AfterLaunchBehavior::DoNothing),
                radio(AfterLaunchBehavior::CloseLauncher),
                radio(AfterLaunchBehavior::MinimizeLauncher),
            ]
            .spacing(5),
        ]
        .spacing(12)
    ]
}

fn opt_changelog(config: &LauncherConfig) -> Column<'_> {
    let lang = config.c_language();
    column![
        widget::checkbox(
            tr(
                lang,
                "Write changelog after mod updates",
                "كتابة سجل التغييرات بعد تحديث المودات",
            ),
            config
                .persistent
                .clone()
                .unwrap_or_default()
                .write_mod_update_changelog,
        )
        .text_shaping(widget::text::Shaping::Advanced)
        .on_toggle(|n| LauncherSettingsMessage::ToggleModUpdateChangelog(n).into()),
        widget::text(tr(
            lang,
            "Writes mod update changes to .minecraft/changelogs",
            "يكتب تغييرات تحديث المودات في .minecraft/changelogs",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
    ]
    .spacing(5)
}
