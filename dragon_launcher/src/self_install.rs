use std::path::{Path, PathBuf};

use ezshortcut::Shortcut;
use ql_core::{err, info};

#[cfg(target_os = "windows")]
use crate::LAUNCHER_ICON;

#[cfg(not(target_os = "windows"))]
const LAUNCHER_ICON_PNG: &[u8] = include_bytes!("../../assets/icon/dragon_logo.png");

/// Returns the canonical per-user installation directory for DragonLauncher.
/// - Windows: `%LOCALAPPDATA%\DragonLauncher`
/// - Linux/BSD: `~/.local/share/DragonLauncher/bin` (or `dirs::data_local_dir()/DragonLauncher`)
/// - macOS: `~/Library/Application Support/DragonLauncher`
#[must_use]
pub fn install_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(dirs::data_local_dir)
            .map(|base| base.join("DragonLauncher"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        dirs::data_local_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")))
            .map(|base| base.join("DragonLauncher"))
    }
}

/// Canonical installed executable path.
#[must_use]
pub fn install_exe_path() -> Option<PathBuf> {
    let dir = install_dir()?;
    #[cfg(target_os = "windows")]
    {
        Some(dir.join("DragonLauncher.exe"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Some(dir.join("dragon_launcher"))
    }
}

/// Returns `true` if the current process is already running from the canonical install directory.
#[must_use]
pub fn is_running_from_install_dir() -> bool {
    let Some(dir) = install_dir() else {
        return false;
    };
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe_parent = exe.parent().and_then(|p| std::fs::canonicalize(p).ok());
    let target_dir = std::fs::canonicalize(&dir).ok();
    match (exe_parent, target_dir) {
        (Some(a), Some(b)) => a == b,
        _ => exe.parent().is_some_and(|p| p == dir),
    }
}

/// Writes the embedded launcher icon file alongside the executable so OS shortcuts
/// always resolve a crisp, up-to-date icon regardless of exe filename changes.
fn write_icon_file(dir: &Path) -> Option<PathBuf> {
    if std::fs::create_dir_all(dir).is_err() {
        return None;
    }
    #[cfg(target_os = "windows")]
    let (file_name, bytes) = ("dragon_logo.ico", LAUNCHER_ICON);
    #[cfg(not(target_os = "windows"))]
    let (file_name, bytes) = ("dragon_logo.png", LAUNCHER_ICON_PNG);

    let icon_path = dir.join(file_name);
    if std::fs::write(&icon_path, bytes).is_ok() {
        Some(icon_path)
    } else {
        None
    }
}

fn build_launcher_shortcut(exe_path: &Path, icon_path: Option<&Path>) -> Shortcut {
    let icon = icon_path
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| exe_path.to_string_lossy().into_owned());
    Shortcut {
        name: "DragonLauncher".to_owned(),
        description: "DragonLauncher — Fast Minecraft Launcher".to_owned(),
        exec: exe_path.to_string_lossy().into_owned(),
        exec_args: Vec::new(),
        icon,
    }
}

/// Creates or refreshes the Desktop and Start Menu shortcuts and forces an OS icon cache refresh.
pub async fn refresh_shortcuts(
    exe_path: &Path,
    desktop: bool,
    start_menu: bool,
) -> Result<(), String> {
    let icon_dir = exe_path
        .parent()
        .map(Path::to_path_buf)
        .or_else(install_dir);
    let icon_path = icon_dir.as_deref().and_then(write_icon_file);
    let shortcut = build_launcher_shortcut(exe_path, icon_path.as_deref());

    if desktop {
        if let Some(desktop_dir) = ezshortcut::get_desktop_dir() {
            shortcut
                .generate(&desktop_dir)
                .await
                .map_err(|e| format!("Failed to update Desktop shortcut: {e}"))?;
        }
    }

    if start_menu {
        shortcut
            .generate_to_applications()
            .await
            .map_err(|e| format!("Failed to update Start Menu shortcut: {e}"))?;
    }

    ezshortcut::refresh_icon_cache();
    Ok(())
}

/// Silently updates any existing Desktop/Start Menu shortcuts to point to the current
/// executable with a fresh icon (called on startup after updates or version upgrades).
pub async fn sync_existing_shortcuts() {
    let Ok(current_exe) = std::env::current_exe() else {
        return;
    };
    let desktop_exists = ezshortcut::get_desktop_dir().is_some_and(|dir| {
        dir.join(format!("DragonLauncher{}", ezshortcut::EXTENSION))
            .exists()
    });
    let menu_exists = ezshortcut::get_menu_path().is_some_and(|dir| {
        dir.join(format!("DragonLauncher{}", ezshortcut::EXTENSION))
            .exists()
    });

    if desktop_exists || menu_exists || is_running_from_install_dir() {
        let create_desktop = desktop_exists;
        let create_menu = menu_exists || is_running_from_install_dir();
        if let Err(e) = refresh_shortcuts(&current_exe, create_desktop, create_menu).await {
            err!("Could not refresh launcher shortcuts: {e}");
        } else {
            info!("Refreshed DragonLauncher shortcuts and icon cache");
        }
    }
}

/// Installs (or updates) this single executable into the canonical install directory,
/// refreshes Desktop & Start Menu shortcuts + icon cache, and returns the installed path.
pub async fn install_self(desktop: bool, start_menu: bool) -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Could not resolve current executable path: {e}"))?;
    let target_exe =
        install_exe_path().ok_or_else(|| "Could not determine installation folder".to_owned())?;
    let target_dir = target_exe
        .parent()
        .ok_or_else(|| "Invalid installation path".to_owned())?;

    tokio::fs::create_dir_all(target_dir)
        .await
        .map_err(|e| format!("Could not create install folder: {e}"))?;

    let same_file = std::fs::canonicalize(&current_exe)
        .ok()
        .zip(std::fs::canonicalize(&target_exe).ok())
        .is_some_and(|(a, b)| a == b);

    if !same_file {
        // Copy via temporary sibling then rename/overwrite for safety.
        let tmp_exe = target_dir.join(if cfg!(target_os = "windows") {
            "DragonLauncher.new.exe"
        } else {
            "dragon_launcher.new"
        });
        tokio::fs::copy(&current_exe, &tmp_exe)
            .await
            .map_err(|e| format!("Could not copy executable to install folder: {e}"))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp_exe, std::fs::Permissions::from_mode(0o755));
        }

        if let Err(rename_err) = tokio::fs::rename(&tmp_exe, &target_exe).await {
            // Fallback direct copy if target exists on Windows
            if let Err(copy_err) = tokio::fs::copy(&tmp_exe, &target_exe).await {
                let _ = tokio::fs::remove_file(&tmp_exe).await;
                return Err(format!(
                    "Could not replace installed executable: {rename_err} / {copy_err}"
                ));
            }
            let _ = tokio::fs::remove_file(&tmp_exe).await;
        }

        // Clean up legacy snake_case binary left over by older separate installer
        #[cfg(target_os = "windows")]
        {
            let legacy = target_dir.join("dragon_launcher.exe");
            if legacy != target_exe && legacy.exists() {
                let _ = tokio::fs::remove_file(&legacy).await;
            }
        }
    }

    refresh_shortcuts(&target_exe, desktop, start_menu).await?;

    // Keep autostart pointing at the installed executable if autostart is already enabled
    if is_autostart_enabled() {
        let _ = set_autostart(true, &target_exe);
    }

    info!("DragonLauncher installed/updated at {:?}", target_exe);
    Ok(target_exe)
}

/// Checks whether "Launch on system startup" is currently configured.
#[must_use]
pub fn is_autostart_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "DragonLauncher",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok_and(|o| o.status.success())
    }
    #[cfg(target_os = "linux")]
    {
        dirs::config_dir()
            .map(|c| c.join("autostart/dragon-launcher.desktop").exists())
            .unwrap_or(false)
    }
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .map(|h| {
                h.join("Library/LaunchAgents/com.ahmaddragon.dragonlauncher.plist")
                    .exists()
            })
            .unwrap_or(false)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

/// Enables or disables launching DragonLauncher automatically on system startup.
pub fn set_autostart(enabled: bool, exe_path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let run_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let status = if enabled {
            let value = format!("\"{}\"", exe_path.display());
            std::process::Command::new("reg")
                .args([
                    "add",
                    run_key,
                    "/v",
                    "DragonLauncher",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &value,
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
        } else {
            std::process::Command::new("reg")
                .args(["delete", run_key, "/v", "DragonLauncher", "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
        };
        match status {
            Ok(s) if s.success() || !enabled => Ok(()),
            Ok(s) => Err(format!("Registry update failed (code: {:?})", s.code())),
            Err(e) => Err(format!("Could not run reg.exe: {e}")),
        }
    }
    #[cfg(target_os = "linux")]
    {
        let autostart_dir = dirs::config_dir()
            .ok_or_else(|| "Could not find XDG config directory".to_owned())?
            .join("autostart");
        let file = autostart_dir.join("dragon-launcher.desktop");
        if enabled {
            std::fs::create_dir_all(&autostart_dir)
                .map_err(|e| format!("Could not create autostart dir: {e}"))?;
            let content = format!(
                "[Desktop Entry]\nType=Application\nName=DragonLauncher\nExec=\"{}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
                exe_path.display()
            );
            std::fs::write(&file, content)
                .map_err(|e| format!("Could not write autostart file: {e}"))?;
        } else if file.exists() {
            let _ = std::fs::remove_file(&file);
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let agents_dir = dirs::home_dir()
            .ok_or_else(|| "Could not find home directory".to_owned())?
            .join("Library/LaunchAgents");
        let plist = agents_dir.join("com.ahmaddragon.dragonlauncher.plist");
        if enabled {
            std::fs::create_dir_all(&agents_dir)
                .map_err(|e| format!("Could not create LaunchAgents dir: {e}"))?;
            let content = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>com.ahmaddragon.dragonlauncher</string>\n  <key>ProgramArguments</key><array><string>{}</string></array>\n  <key>RunAtLoad</key><true/>\n</dict>\n</plist>\n",
                exe_path.display()
            );
            std::fs::write(&plist, content)
                .map_err(|e| format!("Could not write LaunchAgent plist: {e}"))?;
        } else if plist.exists() {
            let _ = std::fs::remove_file(&plist);
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let _ = (enabled, exe_path);
        Ok(())
    }
}
