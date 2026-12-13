use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use ql_core::{LAUNCHER_CACHE_DIR, LAUNCHER_DIR};

use crate::{
    config::LauncherConfig,
    icons::{self},
    menu_renderer::{Column, button_with_icon, checkered_list, tooltip, tr, tsubtitle},
    state::{LauncherSettingsMessage, MenuLauncherSettings, Message, SettingsOutmsg},
};

fn format_storage_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1024 * 1024 {
        format!("{:.0} MB", bytes as f64 / 1_048_576.0)
    } else {
        format!("{} KB", bytes / 1024)
    }
}

fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if metadata.file_type().is_symlink() {
        return 0;
    }
    if metadata.is_file() {
        return metadata.len();
    }
    let Ok(read_dir) = std::fs::read_dir(path) else {
        return 0;
    };
    read_dir
        .flatten()
        .map(|entry| dir_size_bytes(&entry.path()))
        .sum()
}

struct StorageCacheState {
    at: Option<Instant>,
    calculating: bool,
    sizes: [u64; 5],
}

static STORAGE_CACHE: LazyLock<Mutex<StorageCacheState>> = LazyLock::new(|| {
    Mutex::new(StorageCacheState {
        at: None,
        calculating: false,
        sizes: [0; 5],
    })
});

fn storage_rows(lang: &str) -> (Vec<(&'static str, u64)>, bool) {
    const CACHE_TTL: Duration = Duration::from_secs(30);
    let mut should_spawn = false;
    let mut sizes = [0u64; 5];
    let mut has_data = false;

    if let Ok(mut state) = STORAGE_CACHE.lock() {
        sizes = state.sizes;
        has_data = state.at.is_some();
        let is_stale = state.at.is_none_or(|t| t.elapsed() >= CACHE_TTL);
        if is_stale && !state.calculating {
            state.calculating = true;
            should_spawn = true;
        }
    }

    if should_spawn {
        std::thread::spawn(|| {
            let computed = [
                dir_size_bytes(&LAUNCHER_DIR.join("instances")),
                dir_size_bytes(&LAUNCHER_DIR.join("servers")),
                dir_size_bytes(&LAUNCHER_CACHE_DIR),
                dir_size_bytes(&LAUNCHER_DIR.join("logs")),
                dir_size_bytes(&LAUNCHER_DIR.join("java_installs")),
            ];
            if let Ok(mut state) = STORAGE_CACHE.lock() {
                state.sizes = computed;
                state.at = Some(Instant::now());
                state.calculating = false;
            }
        });
    }

    let rows = vec![
        (tr(lang, "Instances", "النسخ"), sizes[0]),
        (tr(lang, "Servers", "السيرفرات"), sizes[1]),
        (tr(lang, "Download cache", "ذاكرة التنزيل المؤقتة"), sizes[2]),
        (tr(lang, "Logs", "السجلات"), sizes[3]),
        (tr(lang, "Java installs", "إصدارات Java المثبّتة"), sizes[4]),
    ];
    (rows, !has_data)
}

impl MenuLauncherSettings {
    pub(super) fn view_launcher_tab<'a>(&'a self, config: &'a LauncherConfig) -> Column<'a> {
        let lang = config.c_language();
        let (storage, is_calculating) = storage_rows(lang);
        let storage_total: u64 = storage.iter().map(|(_, bytes)| *bytes).sum();
        let is_installed = crate::self_install::is_running_from_install_dir();

        checkered_list([
            column![row![
                widget::text(tr(lang, "Launcher Settings", "إعدادات اللانشر"))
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
            ]
            .spacing(12)
            .align_y(Alignment::Center)],
            self.opt_installation(lang, is_installed),
            self.opt_caching(config),
            column![
                widget::text(tr(lang, "Storage", "التخزين"))
                    .size(16)
                    .shaping(widget::text::Shaping::Advanced),
                widget::text(tr(
                    lang,
                    "Disk usage by folder (calculated in the background every 30 seconds).",
                    "مساحة القرص حسب المجلد (تُحسب في الخلفية كل 30 ثانية).",
                ))
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
                widget::column(storage.iter().map(|(label, bytes)| {
                    let size_label = if is_calculating {
                        tr(lang, "Calculating...", "جارٍ الحساب...").to_owned()
                    } else {
                        format_storage_size(*bytes)
                    };
                    row![
                        widget::text(*label)
                            .size(13)
                            .width(Length::Fill)
                            .shaping(widget::text::Shaping::Advanced),
                        widget::text(size_label)
                            .size(12)
                            .style(tsubtitle)
                            .shaping(widget::text::Shaping::Advanced),
                    ]
                    .spacing(8)
                    .into()
                }))
                .spacing(4),
                widget::horizontal_rule(1).style(crate::menu_renderer::barthin),
                row![
                    widget::text(tr(lang, "Total", "المجموع"))
                        .size(13)
                        .width(Length::Fill)
                        .shaping(widget::text::Shaping::Advanced),
                    widget::text(if is_calculating {
                        tr(lang, "Calculating...", "جارٍ الحساب...").to_owned()
                    } else {
                        format_storage_size(storage_total)
                    })
                    .size(12)
                    .style(tsubtitle)
                    .shaping(widget::text::Shaping::Advanced),
                ]
                .spacing(8),
            ]
            .spacing(6),
            column![
                row![
                    button_with_icon(
                        icons::bin_s(12),
                        tr(lang, "Clean unused assets", "تنظيف الموارد غير المستخدمة"),
                        12,
                    )
                    .padding([7, 14])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                    .on_press(LauncherSettingsMessage::CleanAssets.into()),
                ]
                .push_maybe(
                    self.outmsg
                        .as_ref()
                        .filter(|_| matches!(self.outmsg_at, SettingsOutmsg::Assets))
                        .map(|size| {
                            widget::text(format!("{} {size}!", tr(lang, "Cleaned", "تم تنظيف")))
                                .size(14)
                                .shaping(widget::text::Shaping::Advanced)
                        })
                )
                .align_y(Alignment::Center)
                .spacing(10),
                row![
                    button_with_icon(
                        icons::bin_s(12),
                        tr(
                            lang,
                            "Clean unused libraries",
                            "تنظيف المكتبات غير المستخدمة"
                        ),
                        12,
                    )
                    .padding([7, 14])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                    .on_press(LauncherSettingsMessage::CleanLibraries.into()),
                ]
                .push_maybe(
                    self.outmsg
                        .as_ref()
                        .filter(|_| matches!(self.outmsg_at, SettingsOutmsg::Libraries))
                        .map(|size| {
                            widget::text(format!("{} {size}!", tr(lang, "Cleaned", "تم تنظيف")))
                                .size(14)
                                .shaping(widget::text::Shaping::Advanced)
                        })
                )
                .align_y(Alignment::Center)
                .spacing(10),
                row![
                    button_with_icon(
                        icons::bin_s(12),
                        tr(lang, "Clear Java installs", "حذف إصدارات Java المثبّتة"),
                        12,
                    )
                    .padding([7, 14])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                    .on_press(LauncherSettingsMessage::ClearJavaInstalls.into()),
                    widget::text(tr(
                        lang,
                        "Might fix some Java problems.\nPerfectly safe, will be redownloaded.",
                        "قد يصلح بعض مشاكل Java.\nآمن تمامًا، سيتم إعادة تنزيلها تلقائيًا عند الحاجة.",
                    ))
                    .shaping(widget::text::Shaping::Advanced)
                    .style(tsubtitle)
                    .size(12),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .wrap(),
            ]
            .spacing(12),
        ])
    }

    fn opt_installation<'a>(&'a self, lang: &str, is_installed: bool) -> Column<'a> {
        let status_text = if is_installed {
            tr(
                lang,
                "Installed in your user app folder. Updates automatically refresh your Desktop & Start Menu icons.",
                "مثبّت في مجلد التطبيقات الخاص بك. التحديثات تقوم تلقائيًا بتحديث اختصار وأيقونة سطح المكتب وقائمة ابدأ.",
            )
        } else {
            tr(
                lang,
                "Running in portable mode. Click below to install this single file and create Desktop & Start Menu shortcuts.",
                "يعمل حاليًا بوضع محمول. اضغط أدناه لتثبيت اللانشر وإنشاء اختصارات سطح المكتب وقائمة ابدأ وتحديث الأيقونة.",
            )
        };
        let install_btn_label = if is_installed {
            tr(lang, "Repair / Reinstall App", "إصلاح / إعادة التثبيت")
        } else {
            tr(lang, "Install & Create Shortcuts", "تثبيت وإنشاء الاختصارات")
        };

        column![
            widget::text(tr(
                lang,
                "App Installation & Shortcuts",
                "تثبيت اللانشر والاختصارات"
            ))
            .size(16)
            .shaping(widget::text::Shaping::Advanced),
            widget::text(status_text)
                .size(12)
                .style(tsubtitle)
                .shaping(widget::text::Shaping::Advanced),
            row![
                button_with_icon(icons::download_s(12), install_btn_label, 12)
                    .padding([7, 14])
                    .style(crate::stylesheet::styles::LauncherTheme::style_button_primary)
                    .on_press(LauncherSettingsMessage::InstallSelf.into()),
                button_with_icon(
                    icons::refresh_s(12),
                    tr(
                        lang,
                        "Refresh Desktop Shortcut & Icon",
                        "تحديث اختصار وأيقونة سطح المكتب"
                    ),
                    12,
                )
                .padding([7, 14])
                .style(crate::stylesheet::styles::LauncherTheme::style_button_glass)
                .on_press(LauncherSettingsMessage::RefreshShortcuts.into()),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .wrap(),
            widget::checkbox(
                tr(
                    lang,
                    "Start DragonLauncher automatically when your computer starts",
                    "تشغيل DragonLauncher تلقائيًا عند بدء تشغيل الجهاز",
                ),
                self.autostart_enabled,
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .on_toggle(|v| LauncherSettingsMessage::ToggleAutostart(v).into()),
        ]
        .push_maybe(
            self.outmsg
                .as_ref()
                .filter(|_| matches!(self.outmsg_at, SettingsOutmsg::Install))
                .map(|msg| {
                    widget::text(msg)
                        .size(12)
                        .style(|t: &crate::stylesheet::styles::LauncherTheme| widget::text::Style {
                            color: Some(t.accent_primary()),
                        })
                        .shaping(widget::text::Shaping::Advanced)
                }),
        )
        .spacing(8)
    }

    fn opt_caching(&self, config: &LauncherConfig) -> Column<'_> {
        let lang = config.c_language();
        let tip_pos = if lang == "ar" {
            widget::tooltip::Position::Left
        } else {
            widget::tooltip::Position::Right
        };
        column![
            widget::checkbox(
                tr(
                    lang,
                    "Cache downloaded files to disk",
                    "تخزين الملفات المنزّلة على القرص"
                ),
                config.do_cache,
            )
            .text_shaping(widget::text::Shaping::Advanced)
            .on_toggle(|n| LauncherSettingsMessage::ToggleCaching(n).into()),
            widget::text(tr(lang, "(Requires Restart)", "(يتطلب إعادة تشغيل)"))
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
            widget::text(tr(
                lang,
                "- Speeds up downloads for mods, game files, etc.\n- Uses additional disk space",
                "- يسرّع تنزيل المودات وملفات اللعبة وغيرها\n- يستخدم مساحة قرص إضافية",
            ))
            .size(12)
            .style(tsubtitle)
            .shaping(widget::text::Shaping::Advanced),
            widget::Space::with_height(5),
            tooltip(
                row![
                    button_with_icon(
                        icons::bin_s(12),
                        tr(lang, "Clear Download Cache", "مسح ذاكرة التنزيل المؤقتة"),
                        12,
                    )
                    .padding([5, 10])
                    .on_press(LauncherSettingsMessage::ClearDownloadCache.into()),
                    icons::qm_s(12)
                ]
                .push_maybe(
                    self.outmsg
                        .as_ref()
                        .filter(|_| matches!(self.outmsg_at, SettingsOutmsg::Cache))
                        .map(|size| {
                            widget::text(format!("{} {size}!", tr(lang, "Cleaned", "تم تنظيف")))
                                .size(14)
                                .shaping(widget::text::Shaping::Advanced)
                        })
                )
                .align_y(Alignment::Center)
                .spacing(10),
                widget::text(tr(
                    lang,
                    "Caches will be rebuilt once you\nstart downloading content again",
                    "سيُعاد بناء الذاكرة المؤقتة تلقائيًا عند\nبدء تنزيل المحتوى مجددًا",
                ))
                .size(12)
                .shaping(widget::text::Shaping::Advanced),
                tip_pos,
            ),
        ]
        .spacing(5)
    }
}
