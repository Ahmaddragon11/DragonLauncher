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
            "تثبيت وتحديث في ملف واحد (DragonLauncher.exe): يثبّت نفسه ويحدّث نفسه ويجدّد اختصار وأيقونة سطح المكتب تلقائيًا",
            "إصلاح عرض أحدث إصدارات ماين كرافت فور إطلاقها مع زر تحديث فوري لقائمة الإصدارات",
            "أيقونات بلوكات ماين كرافت ثلاثية الأبعاد (32 بلوكًا إيزومتريًا) للنسخ في الشريط الجانبي وشاشة اللعب",
            "مكتبة المودات الشاملة الجديدة: عرض كل المودات المثبتة عبر جميع النسخ، تجميعها في مجلدات، ونقلها لعدة نسخ بضغطة زر",
            "تطوير متجر المودات: CurseForge افتراضيًا، عرض مخصص (1 أو 2 أو 3 أعمدة) مع صور كبيرة، إصلاح اختفاء الأيقونات أثناء التمرير، وصفحة تفاصيل مود جديدة بالكامل",
            "تحسين جذري للأداء واستهلاك كرت الشاشة والذاكرة (إيقاف إعادة الرسم الخاملة، كاش صور LRU، وإصلاح الأعطال)",
            "إصلاح وتطوير شامل للغة العربية واتجاه RTL وتنظيف الواجهة من الخطوط والأزرار المكررة",
        ]
    } else {
        &[
            "Unified single-file DragonLauncher.exe: installs itself, auto-updates itself, and refreshes Desktop/Start Menu shortcuts & Explorer icons",
            "Fixed latest Minecraft versions missing from Create Instance, with a manual Refresh button",
            "32 crisp 3D isometric Minecraft block icons for instances in the sidebar and Play screen",
            "New Global Mods Library: view every installed mod across all instances, organize in custom folders, and batch-copy to multiple instances",
            "Mod Store overhaul: CurseForge default, 1/2/3-column layouts with large icons, fixed icon flicker on deep scroll, and redesigned Mod Details page",
            "Major GPU, RAM & stability optimization: zero idle GPU redraws, LRU disk/memory image cache, and crash fixes",
            "Complete Arabic & RTL layout overhaul and UI decluttering across all screens",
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
            "تطوير AHMADDRAGON — MADE WITH AHMADDRAGON",
        ))
        .size(12)
        .style(tsubtitle)
        .shaping(widget::text::Shaping::Advanced),
        widget::horizontal_rule(1).style(crate::menu_renderer::barthin),
        column(rows).spacing(8),
        widget::horizontal_rule(1).style(crate::menu_renderer::barthin),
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
