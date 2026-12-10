/*
DragonLauncher Setup — modified fork of QuantumLauncher
Modified by AHMADDRAGON, 2026-12-09. MADE WITH AHMADDRAGON.
Original QuantumLauncher Copyright (C) 2026 Mrmayman & Contributors

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.
*/

#![windows_subsystem = "windows"]

use std::path::{Path, PathBuf};

use iced::widget::{self, column, row};
use iced::{Alignment, Task};

const LOGO: &[u8] = include_bytes!("../../assets/icon/dragon_logo.png");

struct App {
    desktop_shortcut: bool,
    autostart: bool,
    launch_after: bool,
    status: String,
    done: bool,
    arabic: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            desktop_shortcut: true,
            autostart: false,
            launch_after: true,
            status: String::new(),
            done: false,
            arabic: true,
        }
    }
}

#[derive(Clone, Debug)]
enum Message {
    ToggleDesktopShortcut(bool),
    ToggleAutostart(bool),
    ToggleLaunch(bool),
    SetArabic(bool),
    Install,
    Close,
}

fn main() {
    let _ = iced::application("DragonLauncher Setup", update, view)
        .window(iced::window::Settings {
            size: iced::Size {
                width: 500.0,
                height: 480.0,
            },
            resizable: false,
            ..Default::default()
        })
        .run();
}

fn view(app: &App) -> iced::Element<'_, Message> {
    let t = |en: &'static str, ar: &'static str| if app.arabic { ar } else { en };

    column![
        widget::image(widget::image::Handle::from_bytes(LOGO)).height(110),
        widget::text(t("DragonLauncher Setup", "إعداد DragonLauncher")).size(26),
        widget::text("DragonLauncher by AHMADDRAGON").size(13),
        row![
            widget::button(widget::text("English").size(13))
                .padding([4, 10])
                .on_press(Message::SetArabic(false)),
            widget::button(widget::text("العربية").size(13))
                .padding([4, 10])
                .on_press(Message::SetArabic(true)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        widget::Space::with_height(6),
        column![
            widget::checkbox(
                t(
                    "Create a desktop shortcut (DragonLauncher)",
                    "إنشاء اختصار على سطح المكتب (DragonLauncher)",
                ),
                app.desktop_shortcut,
            )
            .on_toggle(Message::ToggleDesktopShortcut),
            widget::checkbox(
                t(
                    "Start DragonLauncher when this computer starts (autostart)",
                    "تشغيل DragonLauncher عند بدء التشغيل (التشغيل التلقائي)",
                ),
                app.autostart,
            )
            .on_toggle(Message::ToggleAutostart),
            widget::checkbox(
                t(
                    "Launch DragonLauncher after setup",
                    "تشغيل DragonLauncher بعد التثبيت",
                ),
                app.launch_after
            )
            .on_toggle(Message::ToggleLaunch),
        ]
        .spacing(10)
        .align_x(Alignment::Start),
        widget::Space::with_height(6),
        row![
            widget::button(widget::text(if app.done {
                t("Installed", "تم التثبيت")
            } else {
                t("Install", "تثبيت")
            }))
            .padding([8, 20])
            .on_press_maybe((!app.done).then_some(Message::Install)),
            widget::button(widget::text(t("Close", "إغلاق")))
                .padding([8, 20])
                .on_press(Message::Close),
        ]
        .spacing(10),
        widget::text(&app.status).size(12),
    ]
    .spacing(10)
    .padding(20)
    .align_x(Alignment::Center)
    .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::ToggleDesktopShortcut(value) => app.desktop_shortcut = value,
        Message::ToggleAutostart(value) => app.autostart = value,
        Message::ToggleLaunch(value) => app.launch_after = value,
        Message::SetArabic(value) => app.arabic = value,
        Message::Close => std::process::exit(0),
        Message::Install => {
            let ar = app.arabic;
            let source = target_exe();
            if !source.exists() {
                app.status = format!(
                    "{}\n{}",
                    if ar {
                        "خطأ: لم يتم العثور على ملف DragonLauncher التنفيذي بجانب المثبّت:"
                    } else {
                        "Error: DragonLauncher executable not found next to the installer:"
                    },
                    source.display()
                );
                return Task::none();
            }

            // Copy (replace) into the install dir so every install updates
            // the previous version in place.
            let exe = match install_copy(&source) {
                Some(path) => path,
                None => {
                    app.status = if ar {
                        "خطأ: تعذّر نسخ DragonLauncher إلى مجلد التثبيت (هل هو يعمل الآن؟ أغلقه وحاول مجددًا)."
                            .to_owned()
                    } else {
                        "Error: could not copy DragonLauncher into the install folder (is it running? close it and retry).".to_owned()
                    };
                    return Task::none();
                }
            };

            let mut notes: Vec<String> = Vec::new();
            notes.push(
                if ar {
                    format!("تم التثبيت في: {}", exe.display())
                } else {
                    format!("Installed to: {}", exe.display())
                },
            );
            if app.desktop_shortcut {
                notes.push(
                    if create_desktop_shortcut(&exe) {
                        if ar {
                            "اختصار سطح المكتب: تم إنشاؤه."
                        } else {
                            "Desktop shortcut: created."
                        }
                    } else if ar {
                        "اختصار سطح المكتب: فشل."
                    } else {
                        "Desktop shortcut: FAILED."
                    }
                    .to_owned(),
                );
            } else {
                remove_desktop_shortcut(&exe);
                notes.push(
                    if ar {
                        "اختصار سطح المكتب: لم يُنشأ."
                    } else {
                        "Desktop shortcut: not created."
                    }
                    .to_owned(),
                );
            }

            notes.push(
                if set_autostart(&exe, app.autostart) {
                    if app.autostart {
                        if ar {
                            "التشغيل التلقائي: مفعّل."
                        } else {
                            "Autostart: enabled."
                        }
                    } else if ar {
                        "التشغيل التلقائي: معطّل."
                    } else {
                        "Autostart: disabled."
                    }
                } else if ar {
                    "التشغيل التلقائي: فشل."
                } else {
                    "Autostart: FAILED."
                }
                .to_owned(),
            );

            app.done = true;
            if app.launch_after {
                match std::process::Command::new(&exe).spawn() {
                    Ok(_) => notes.push(
                        if ar {
                            "جارٍ تشغيل DragonLauncher..."
                        } else {
                            "Launching DragonLauncher..."
                        }
                        .to_owned(),
                    ),
                    Err(err) => notes.push(format!(
                        "{}: {err}",
                        if ar {
                            "تعذّر تشغيل DragonLauncher"
                        } else {
                            "Could not launch DragonLauncher"
                        }
                    )),
                }
            }
            app.status = notes.join("\n");
        }
    }
    Task::none()
}

/// The launcher executable this setup installs helpers for: `DRAGON_LAUNCHER_EXE`
/// if set, otherwise `dragon_launcher[.exe]` next to this installer.
fn target_exe() -> PathBuf {
    if let Ok(path) = std::env::var("DRAGON_LAUNCHER_EXE")
        && !path.is_empty()
    {
        return PathBuf::from(path);
    }
    let exe_name = if cfg!(target_os = "windows") {
        "dragon_launcher.exe"
    } else {
        "dragon_launcher"
    };
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(exe_name)))
        .unwrap_or_else(|| PathBuf::from(exe_name))
}

fn exe_file_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "dragon_launcher.exe"
    } else {
        "dragon_launcher"
    }
}

fn install_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(home_dir)
            .map(|p| p.join("DragonLauncher"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        home_dir().map(|p| p.join(".local").join("share").join("DragonLauncher"))
    }
}

/// Copy the launcher into the install dir, replacing any previous version.
/// Returns the installed exe path.
fn install_copy(source: &Path) -> Option<PathBuf> {
    let dir = install_dir()?;
    let dest = dir.join(exe_file_name());
    let same = std::fs::canonicalize(source).ok() == std::fs::canonicalize(&dest).ok()
        && std::fs::canonicalize(source).is_ok();
    if same {
        return Some(dest);
    }
    stop_running_launcher();
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::copy(source, &dest).ok()?;
    Some(dest)
}

fn stop_running_launcher() {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("taskkill")
            .args(["/IM", exe_file_name(), "/F"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("pkill")
            .args(["-x", "dragon_launcher"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
}

fn desktop_dir() -> Option<PathBuf> {
    let home = home_dir()?;
    if cfg!(target_os = "windows") {
        let onedrive_desktop = home.join("OneDrive").join("Desktop");
        if onedrive_desktop.is_dir() {
            return Some(onedrive_desktop);
        }
    }
    Some(home.join("Desktop"))
}

#[cfg(target_os = "windows")]
fn create_desktop_shortcut(exe: &Path) -> bool {
    let Some(desktop) = desktop_dir() else {
        return false;
    };
    if std::fs::create_dir_all(&desktop).is_err() {
        return false;
    }
    let link = desktop.join("DragonLauncher.lnk");
    let esc = |path: &Path| path.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$s=(New-Object -COM WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';$s.WorkingDirectory='{}';\
         $s.Description='DragonLauncher';$s.IconLocation='{},0';$s.Save()",
        esc(&link),
        esc(exe),
        esc(exe.parent().unwrap_or_else(|| Path::new("."))),
        esc(exe),
    );
    std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
fn remove_desktop_shortcut(_exe: &Path) {
    if let Some(desktop) = desktop_dir() {
        let _ = std::fs::remove_file(desktop.join("DragonLauncher.lnk"));
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn desktop_entry(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=DragonLauncher\nExec=\"{}\"\nIcon={}\nCategories=Game;\nTerminal=false\n",
        exe.display(),
        exe.display(),
    )
}

#[cfg(all(unix, not(target_os = "macos")))]
fn create_desktop_shortcut(exe: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Some(desktop) = desktop_dir() else {
        return false;
    };
    if std::fs::create_dir_all(&desktop).is_err() {
        return false;
    }
    let path = desktop.join("DragonLauncher.desktop");
    if std::fs::write(&path, desktop_entry(exe)).is_err() {
        return false;
    }
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    true
}

#[cfg(all(unix, not(target_os = "macos")))]
fn remove_desktop_shortcut(_exe: &Path) {
    if let Some(desktop) = desktop_dir() {
        let _ = std::fs::remove_file(desktop.join("DragonLauncher.desktop"));
    }
}

#[cfg(target_os = "macos")]
fn create_desktop_shortcut(exe: &Path) -> bool {
    let Some(desktop) = desktop_dir() else {
        return false;
    };
    if std::fs::create_dir_all(&desktop).is_err() {
        return false;
    }
    let link = desktop.join("DragonLauncher");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(exe, &link).is_ok()
}

#[cfg(target_os = "macos")]
fn remove_desktop_shortcut(_exe: &Path) {
    if let Some(desktop) = desktop_dir() {
        let _ = std::fs::remove_file(desktop.join("DragonLauncher"));
    }
}

#[cfg(not(any(target_os = "windows", unix)))]
fn create_desktop_shortcut(_exe: &Path) -> bool {
    false
}

#[cfg(not(any(target_os = "windows", unix)))]
fn remove_desktop_shortcut(_exe: &Path) {}

#[cfg(target_os = "windows")]
fn set_autostart(exe: &Path, enable: bool) -> bool {
    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let result = if enable {
        std::process::Command::new("reg")
            .args([
                "add",
                KEY,
                "/v",
                "DragonLauncher",
                "/t",
                "REG_SZ",
                "/d",
                &format!("\"{}\"", exe.display()),
                "/f",
            ])
            .status()
    } else {
        std::process::Command::new("reg")
            .args(["delete", KEY, "/v", "DragonLauncher", "/f"])
            .status()
    };
    // For disabling, success means "the value is gone" either way.
    result.map(|s| s.success() || !enable).unwrap_or(false)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn set_autostart(exe: &Path, enable: bool) -> bool {
    let Some(home) = home_dir() else {
        return false;
    };
    let dir = home.join(".config").join("autostart");
    let path = dir.join("dragon-launcher.desktop");
    if !enable {
        let _ = std::fs::remove_file(&path);
        return true;
    }
    std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&path, desktop_entry(exe)).is_ok()
}

#[cfg(target_os = "macos")]
fn set_autostart(exe: &Path, enable: bool) -> bool {
    let Some(home) = home_dir() else {
        return false;
    };
    let dir = home.join("Library").join("LaunchAgents");
    let path = dir.join("io.github.AHMADDRAGON.DragonLauncher.plist");
    if !enable {
        let _ = std::fs::remove_file(&path);
        return true;
    }
    let escaped = exe
        .display()
        .to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\"><dict>\n\
         <key>Label</key><string>io.github.AHMADDRAGON.DragonLauncher</string>\n\
         <key>ProgramArguments</key><array><string>{escaped}</string></array>\n\
         <key>RunAtLoad</key><true/>\n\
         </dict></plist>\n"
    );
    std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&path, plist).is_ok()
}

#[cfg(not(any(target_os = "windows", unix)))]
fn set_autostart(_exe: &Path, _enable: bool) -> bool {
    false
}
