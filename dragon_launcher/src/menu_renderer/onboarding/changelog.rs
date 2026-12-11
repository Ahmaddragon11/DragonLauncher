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
            "شاشة بداية متحركة عند تشغيل اللانشر مع أنيميشن سلس وتصميم Dragon Aurora",
            "تنظيم جديد للشريط الجانبي مع إصلاح نظام المجلدات والمجلدات الفرعية وفتح/طي الكل",
            "ميزة نسخ النسخ مع التخصيص (المودات، الإعدادات، العوالم، الحزم، اللقطات) واللصق داخل أي مجلد",
            "إصلاح متجر المودات بالكامل: ثبات التمرير عند التحميل، حالة التحميل والتثبيت، وعدم العودة للمودات عند تثبيت المودباكات",
            "فحص وتحديث تلقائي للمودات لكل نسخة مع زر تحديث فوري لكل مود ومجموعات مودات جاهزة قابلة للتركيب في أي نسخة",
            "إصلاح مثبّت Forge و NeoForge وإعادة تصميم جميع شاشات التحميل والتثبيت ببطاقات زجاجية واضحة",
            "تحسين نظام التحديث التلقائي من GitHub مع التحقق من سلامة الملف وإعادة المحاولة وملاحظات الإصدار",
        ]
    } else {
        &[
            "Animated startup splash screen with smooth cubic ease-out progress and Dragon Aurora glow",
            "Reorganized left sidebar with fixed in-place folder deletion, subfolders, counts, and Expand/Collapse All",
            "Instance Duplicate / Copy with Customization (Mods, Configs, Worlds, Packs, Screenshots) and Paste into any folder",
            "Fixed Mod Store: preserved scroll position while downloading, live animated Installing/Installed states, and Modpacks stay in Modpacks",
            "Automatic per-instance mod update checks with one-click per-mod updates and reusable global Mod Collections",
            "Fixed Forge & NeoForge installers (async execution, proper Java selection, accurate progress) and unified opaque download cards",
            "Hardened GitHub auto-updater with download size verification, Retry on error, release notes link, and cross-drive Windows updates",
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
