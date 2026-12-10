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
}

impl Default for App {
    fn default() -> Self {
        Self {
            desktop_shortcut: true,
            autostart: false,
            launch_after: true,
            status: String::new(),
            done: false,
        }
    }
}

#[derive(Clone, Debug)]
enum Message {
    ToggleDesktopShortcut(bool),
    ToggleAutostart(bool),
    ToggleLaunch(bool),
    Install,
    Close,
}

fn main() {
    let _ = iced::application("DragonLauncher Setup", update, view)
        .window(iced::window::Settings {
            size: iced::Size {
                width: 440.0,
                height: 360.0,
            },
            resizable: false,
            ..Default::default()
        })
        .run();
}

fn view(app: &App) -> iced::Element<'_, Message> {
    column![
        widget::image(widget::image::Handle::from_bytes(LOGO)).height(64),
        widget::text("DragonLauncher Setup").size(24),
        widget::text("DragonLauncher by AHMADDRAGON").size(13),
        widget::Space::with_height(6),
        column![
            widget::checkbox(
                "Create a desktop shortcut (DragonLauncher)",
                app.desktop_shortcut,
            )
            .on_toggle(Message::ToggleDesktopShortcut),
            widget::checkbox(
                "Start DragonLauncher when this computer starts (autostart)",
                app.autostart,
            )
            .on_toggle(Message::ToggleAutostart),
            widget::checkbox("Launch DragonLauncher after setup", app.launch_after)
                .on_toggle(Message::ToggleLaunch),
        ]
        .spacing(10)
        .align_x(Alignment::Start),
        widget::Space::with_height(6),
        row![
            widget::button(widget::text(if app.done {
                "Installed"
            } else {
                "Install"
            }))
            .padding([6, 16])
            .on_press_maybe((!app.done).then_some(Message::Install)),
            widget::button(widget::text("Close"))
                .padding([6, 16])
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
        Message::Close => std::process::exit(0),
        Message::Install => {
            let exe = target_exe();
            if !exe.exists() {
                app.status = format!(
                    "Error: DragonLauncher executable not found next to the installer:\n{}",
                    exe.display()
                );
                return Task::none();
            }

            let mut notes: Vec<String> = Vec::new();
            if app.desktop_shortcut {
                notes.push(
                    if create_desktop_shortcut(&exe) {
                        "Desktop shortcut: created."
                    } else {
                        "Desktop shortcut: FAILED (see above path permissions)."
                    }
                    .to_owned(),
                );
            } else {
                remove_desktop_shortcut(&exe);
                notes.push("Desktop shortcut: not created.".to_owned());
            }

            notes.push(
                if set_autostart(&exe, app.autostart) {
                    if app.autostart {
                        "Autostart: enabled."
                    } else {
                        "Autostart: disabled."
                    }
                } else {
                    "Autostart: FAILED."
                }
                .to_owned(),
            );

            app.done = true;
            if app.launch_after {
                match std::process::Command::new(&exe).spawn() {
                    Ok(_) => notes.push("Launching DragonLauncher...".to_owned()),
                    Err(err) => notes.push(format!("Could not launch DragonLauncher: {err}")),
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
