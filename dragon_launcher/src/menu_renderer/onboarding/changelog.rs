use iced::widget::{self, column, text};
use ql_core::LAUNCHER_VERSION_NAME;

use crate::{
    config::LauncherConfig,
    menu_renderer::{Element, tr, tsubtitle},
};

pub fn changelog(config: &LauncherConfig) -> Element<'static> {
    let lang = config.c_language();

    let items: &[&str] = if lang == "ar" {
        &[
            "ثيمات داكنة مميزة جديدة: سماوي الأوبسيديان، بنفسجي الفراغ، قمر الدم",
            "دعم كامل للغة العربية مع اتجاه RTL (الشريط الجانبي يمينًا)",
            "أيقونات بلوكات جاهزة لكل نسخة وسكن خاص لكل نسخة",
            "تبويبات: الملفات، العوالم مع النسخ الاحتياطي، اللقطات مع الحذف",
            "بروفايلات مودات، كشف التكرار، وبريسيتات أداء RAM",
            "لوحة تخزين وتحليلات أعطال في السجلات",
            "تحسينات أداء واستهلاك ذاكرة في كل الشاشات",
        ]
    } else {
        &[
            "New distinctive dark themes: Obsidian Cyan, Void Violet, Blood Moon",
            "Full Arabic support with RTL layout (sidebar on the right)",
            "Ready-made block icons and per-instance skins",
            "Tabs: Files, Worlds with backups, Screenshots with delete",
            "Mod profiles, duplicate detector, and RAM performance presets",
            "Storage dashboard and crash hints in Logs",
            "Performance and memory improvements across all screens",
        ]
    };

    let rows = items.iter().map(|item| -> Element<'static> {
        text(format!("• {item}"))
            .size(14)
            .shaping(widget::text::Shaping::Advanced)
            .into()
    });

    column![
        text(format!("DragonLauncher v{LAUNCHER_VERSION_NAME}"))
            .size(32)
            .shaping(widget::text::Shaping::Advanced),
        text(tr(
            lang,
            "What's new in DragonLauncher",
            "ما الجديد في DragonLauncher",
        ))
        .size(20)
        .shaping(widget::text::Shaping::Advanced),
        text(tr(
            lang,
            "By AHMADDRAGON — MADE WITH AHMADDRAGON",
            "بواسطة AHMADDRAGON — MADE WITH AHMADDRAGON",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
        widget::horizontal_rule(1),
        column(rows).spacing(8),
        widget::horizontal_rule(1),
        text(tr(
            lang,
            "Press Continue below to start playing!",
            "اضغط متابعة بالأسفل لتبدأ اللعب!",
        ))
        .size(16)
        .shaping(widget::text::Shaping::Advanced),
    ]
    .padding(16)
    .spacing(12)
    .into()
}
