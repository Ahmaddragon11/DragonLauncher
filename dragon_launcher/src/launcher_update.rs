use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, mpsc::Sender},
    time::{Duration, SystemTime},
};

use ql_core::{
    GenericProgress, IntoIoError, IoError, JsonError, LAUNCHER_DIR, LAUNCHER_VERSION,
    RequestError, download,
    file_utils::{self, exists},
    impl_3_errs_jri, info,
};
use serde::Deserialize;
use thiserror::Error;
use tokio::task::JoinError;

#[derive(Debug, Clone)]
pub struct AvailableUpdate {
    pub tag: String,
    pub url: String,
    pub release_url: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct StagedUpdate {
    pub tag: String,
    pub release_url: String,
    pub staged_path: PathBuf,
    #[allow(dead_code)]
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub enum UpdateCheckInfo {
    UpToDate,
    NewVersion {
        #[allow(dead_code)]
        url: String,
        available: AvailableUpdate,
    },
}

const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/Ahmaddragon11/DragonLauncher/releases";
const GITHUB_RELEASES_PAGE: &str =
    "https://github.com/Ahmaddragon11/DragonLauncher/releases";

/// Checks GitHub Releases for a newer DragonLauncher version (or a newer
/// rolling CI release asset for the same tag) that ships a binary for this platform.
pub async fn check() -> Result<UpdateCheckInfo, UpdateError> {
    const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

    let json: Vec<GithubRelease> = tokio::time::timeout(
        CHECK_TIMEOUT,
        download(GITHUB_RELEASES_API)
            .uncached()
            .user_agent_ql()
            .json(),
    )
    .await
    .map_err(|_| UpdateError::Timeout("checking for launcher updates"))??;

    let mut best: Option<(semver::Version, GithubRelease, GithubAsset)> = None;
    let mut saw_any_valid_tag = false;
    let mut last_invalid_tag: Option<String> = None;

    for release in json {
        if release.draft || release.prerelease {
            continue;
        }
        let Some(parsed) = parse_release_tag(&release.tag_name) else {
            last_invalid_tag = Some(release.tag_name.clone());
            continue;
        };
        saw_any_valid_tag = true;
        let Some(asset) = pick_platform_asset(&release.assets).cloned() else {
            continue;
        };
        let is_better = match &best {
            None => true,
            Some((best_ver, _, best_asset)) => match parsed.cmp(best_ver) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Less => false,
                std::cmp::Ordering::Equal => asset.updated_at > best_asset.updated_at,
            },
        };
        if is_better {
            best = Some((parsed, release, asset));
        }
    }

    let (version, latest, matching_asset) = match best {
        Some(found) => found,
        None => {
            if saw_any_valid_tag {
                return Err(UpdateError::NoMatchingDownloadFound);
            }
            return match last_invalid_tag {
                Some(tag) => Err(UpdateError::InvalidVersionTag(tag)),
                None => Err(UpdateError::NoReleases),
            };
        }
    };

    let is_newer = match version.cmp(&LAUNCHER_VERSION) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => return Ok(UpdateCheckInfo::UpToDate),
        std::cmp::Ordering::Equal => is_rolling_asset_newer(&matching_asset),
    };

    if !is_newer {
        return Ok(UpdateCheckInfo::UpToDate);
    }

    let release_url = if latest.html_url.is_empty() {
        format!("{GITHUB_RELEASES_PAGE}/tag/{}", latest.tag_name)
    } else {
        latest.html_url.clone()
    };

    let available = AvailableUpdate {
        tag: latest.tag_name.clone(),
        url: matching_asset.browser_download_url.clone(),
        release_url,
        asset_name: matching_asset.name.clone(),
        asset_size: matching_asset.size,
        updated_at: matching_asset.updated_at.clone(),
    };

    Ok(UpdateCheckInfo::NewVersion {
        url: available.url.clone(),
        available,
    })
}

fn parse_release_tag(raw: &str) -> Option<semver::Version> {
    let mut tag = raw.trim().to_owned();
    if let Some(stripped) = tag.strip_prefix('v').or_else(|| tag.strip_prefix('V')) {
        tag = stripped.to_owned();
    }
    if tag
        .trim_end_matches(|c: char| c.is_numeric())
        .ends_with("-D")
    {
        return None;
    }
    // Strip rolling CI short-SHA suffixes like `0.6.0-abc1234` so they compare
    // as equal to `0.6.0` (where timestamp check handles rolling builds) rather
    // than semver pre-releases lower than `0.6.0`.
    if let Some((base, suffix)) = tag.split_once('-')
        && suffix.len() >= 6
        && suffix.len() <= 12
        && suffix.chars().all(|c| c.is_ascii_hexdigit())
    {
        tag = base.to_owned();
    }
    if tag.chars().filter(|n| *n == '.').count() == 1 {
        tag.push_str(".0");
    }
    semver::Version::parse(&tag).ok()
}

/// For rolling CI builds that reuse the same tag (e.g. `v0.5.3` rebuilt on `main`),
/// treat the release asset as newer when its `updated_at` timestamp is at least
/// 10 minutes newer than the currently running executable's modification time.
fn is_rolling_asset_newer(asset: &GithubAsset) -> bool {
    let Ok(remote_dt) = chrono::DateTime::parse_from_rfc3339(&asset.updated_at) else {
        return false;
    };
    let remote_sys: SystemTime = remote_dt.into();
    let Ok(exe_path) = std::env::current_exe() else {
        return false;
    };
    let Ok(meta) = std::fs::metadata(&exe_path) else {
        return false;
    };
    let Ok(exe_mtime) = meta.modified() else {
        return false;
    };
    const GRACE: Duration = Duration::from_secs(600);
    remote_sys
        .duration_since(exe_mtime)
        .is_ok_and(|delta| delta > GRACE)
}

fn pick_platform_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    let os_tokens: &[&str] = if cfg!(target_os = "windows") {
        &["windows", "win"]
    } else if cfg!(target_os = "macos") {
        &["macos", "darwin", "osx"]
    } else if cfg!(target_os = "linux") {
        &["linux"]
    } else {
        return None;
    };

    let arch_tokens: &[&str] = if cfg!(target_arch = "x86_64") {
        &["x64", "x86_64", "amd64"]
    } else if cfg!(target_arch = "aarch64") {
        &["arm64", "aarch64"]
    } else if cfg!(target_arch = "x86") {
        &["x86", "i686"]
    } else {
        return None;
    };

    let matches_platform = |name: &str| {
        let lower = name.to_ascii_lowercase();
        if lower.contains("installer") {
            return false;
        }
        let os_ok = os_tokens.iter().any(|t| lower.contains(t));
        let arch_ok = arch_tokens.iter().any(|t| lower.contains(t));
        os_ok && arch_ok
    };

    // On Windows, prefer the standalone portable `.exe` over `.zip`
    if cfg!(target_os = "windows")
        && let Some(exe) = assets.iter().find(|a| {
            let lower = a.name.to_ascii_lowercase();
            matches_platform(&lower) && lower.ends_with(".exe")
        })
    {
        return Some(exe);
    }

    // Next prefer archive (.zip / .tar.gz) matching OS + arch
    assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        matches_platform(&lower) && (lower.ends_with(".zip") || lower.ends_with(".tar.gz"))
    })
}

/// Downloads the available update in the background into `<LAUNCHER_DIR>/updates/`
/// and extracts the executable if it was packaged in an archive.
pub async fn download_to_staging(update: AvailableUpdate) -> Result<StagedUpdate, UpdateError> {
    const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);

    let updates_dir = LAUNCHER_DIR.join("updates");
    tokio::fs::create_dir_all(&updates_dir)
        .await
        .path(&updates_dir)?;

    let staged_bin_name = if cfg!(target_os = "windows") {
        "DragonLauncher-update.exe"
    } else {
        "dragon_launcher-update"
    };
    let staged_bin_path = updates_dir.join(staged_bin_name);
    let marker_path = updates_dir.join("staged_meta.txt");
    let expected_marker = format!("{}|{}|{}", update.tag, update.updated_at, update.asset_size);

    // Skip re-downloading if this exact release is already staged cleanly
    if exists(&staged_bin_path).await
        && let Ok(existing_marker) = tokio::fs::read_to_string(&marker_path).await
        && existing_marker.trim() == expected_marker
    {
        info!("Using already-staged launcher update {}", update.tag);
        return Ok(StagedUpdate {
            tag: update.tag,
            release_url: update.release_url,
            staged_path: staged_bin_path,
            updated_at: update.updated_at,
        });
    }

    let raw_target = updates_dir.join(&update.asset_name);
    let part_target = updates_dir.join(format!("{}.part", update.asset_name));

    info!("Downloading launcher update {} in background...", update.tag);
    tokio::time::timeout(
        DOWNLOAD_TIMEOUT,
        download(&update.url)
            .uncached()
            .user_agent_ql()
            .path(&part_target),
    )
    .await
    .map_err(|_| UpdateError::Timeout("downloading new launcher version"))??;

    // Verify downloaded file is complete before replacing any staged binary.
    let downloaded_size = tokio::fs::metadata(&part_target)
        .await
        .path(&part_target)?
        .len();
    if downloaded_size == 0
        || (update.asset_size > 0 && downloaded_size != update.asset_size)
    {
        _ = tokio::fs::remove_file(&part_target).await;
        return Err(UpdateError::IncompleteDownload {
            expected: update.asset_size,
            actual: downloaded_size,
        });
    }

    tokio::fs::rename(&part_target, &raw_target)
        .await
        .path(&raw_target)?;

    let lower_name = update.asset_name.to_ascii_lowercase();
    if lower_name.ends_with(".exe") {
        if raw_target != staged_bin_path {
            _ = tokio::fs::remove_file(&staged_bin_path).await;
            tokio::fs::rename(&raw_target, &staged_bin_path)
                .await
                .path(&staged_bin_path)?;
        }
    } else if let Some(kind) = archive_kind(&update.url) {
        let extract_dir = updates_dir.join("extracted");
        if exists(&extract_dir).await {
            _ = tokio::fs::remove_dir_all(&extract_dir).await;
        }
        tokio::fs::create_dir_all(&extract_dir)
            .await
            .path(&extract_dir)?;

        let bytes = tokio::fs::read(&raw_target).await.path(&raw_target)?;
        match kind {
            ArchiveKind::Zip => {
                file_utils::extract_zip_archive(std::io::Cursor::new(bytes), &extract_dir, true)
                    .await?;
            }
            ArchiveKind::TarGz => {
                let dir_clone = extract_dir.clone();
                tokio::task::spawn_blocking(move || {
                    file_utils::extract_tar_gz(&bytes, &dir_clone)
                })
                .await?
                .map_err(UpdateError::TarGz)?;
            }
        }
        _ = tokio::fs::remove_file(&raw_target).await;

        let extracted_exe = find_launcher_binary_in(&extract_dir)
            .ok_or_else(|| UpdateError::MissingExtractedExe(extract_dir.clone()))?;
        _ = tokio::fs::remove_file(&staged_bin_path).await;
        tokio::fs::rename(&extracted_exe, &staged_bin_path)
            .await
            .path(&staged_bin_path)?;
        _ = tokio::fs::remove_dir_all(&extract_dir).await;
    } else {
        return Err(UpdateError::UnknownFileExtension(update.url));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&staged_bin_path, std::fs::Permissions::from_mode(0o755));
    }

    let _ = tokio::fs::write(&marker_path, expected_marker).await;

    info!("Launcher update {} staged at {:?}", update.tag, staged_bin_path);
    Ok(StagedUpdate {
        tag: update.tag,
        release_url: update.release_url,
        staged_path: staged_bin_path,
        updated_at: update.updated_at,
    })
}

fn find_launcher_binary_in(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_launcher_binary_in(&path) {
                return Some(found);
            }
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if lower.contains("installer") {
            continue;
        }
        if cfg!(target_os = "windows") {
            if lower.ends_with(".exe")
                && (lower.contains("dragonlauncher") || lower.contains("dragon_launcher"))
            {
                return Some(path);
            }
        } else if lower == "dragon_launcher" || lower == "dragonlauncher" {
            return Some(path);
        }
    }
    None
}

/// Applies an already-downloaded [`StagedUpdate`] by spawning a tiny detached
/// OS helper that waits for this process to exit, swaps the staged executable
/// into place over the running binary, and optionally relaunches it.
pub fn apply_staged_update(staged: &StagedUpdate, relaunch: bool) -> Result<(), UpdateError> {
    let current_exe = std::env::current_exe().map_err(UpdateError::CurrentExeError)?;
    let pid = std::process::id();

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let updates_dir = LAUNCHER_DIR.join("updates");
        let _ = std::fs::create_dir_all(&updates_dir);
        let script_path = updates_dir.join("apply_update.cmd");

        let staged_str = staged.staged_path.to_string_lossy();
        let target_str = current_exe.to_string_lossy();
        let marker_str = updates_dir.join("staged_meta.txt");
        let marker_str = marker_str.to_string_lossy();
        let relaunch_line = if relaunch {
            format!("start \"\" \"{target_str}\" --post-update")
        } else {
            format!("start \"\" \"{target_str}\" --refresh-shortcuts")
        };

        // Use copy /Y + del instead of move /Y so updates work reliably even
        // when %APPDATA% (C:) and the launcher executable (e.g. D:) are on different drives.
        let script = format!(
            "@echo off\r\n\
             setlocal\r\n\
             set \"PID={pid}\"\r\n\
             for /L %%i in (1,1,40) do (\r\n\
               tasklist /FI \"PID eq %PID%\" 2>nul | find \"%PID%\" >nul\r\n\
               if errorlevel 1 goto :replace\r\n\
               timeout /t 1 /nobreak >nul\r\n\
             )\r\n\
             :replace\r\n\
             for /L %%j in (1,1,15) do (\r\n\
               copy /Y \"{staged_str}\" \"{target_str}\" >nul 2>&1\r\n\
               if not errorlevel 1 (\r\n\
                 del /F /Q \"{staged_str}\" >nul 2>&1\r\n\
                 goto :done\r\n\
               )\r\n\
               timeout /t 1 /nobreak >nul\r\n\
             )\r\n\
             :done\r\n\
             del /F /Q \"{marker_str}\" >nul 2>&1\r\n\
             {relaunch_line}\r\n\
             del /F /Q \"%~f0\" >nul 2>&1\r\n"
        );

        std::fs::write(&script_path, script).path(&script_path)?;
        Command::new("cmd")
            .args(["/C", &script_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .path(&script_path)?;
    }

    #[cfg(unix)]
    {
        let marker = LAUNCHER_DIR.join("updates/staged_meta.txt");
        let relaunch_flag = if relaunch { "1" } else { "0" };
        let script = r#"
PID="$1"; STAGED="$2"; TARGET="$3"; MARKER="$4"; RELAUNCH="$5"
i=0
while kill -0 "$PID" 2>/dev/null && [ "$i" -lt 40 ]; do
  sleep 0.25
  i=$((i + 1))
done
mv -f "$STAGED" "$TARGET" 2>/dev/null || cp -f "$STAGED" "$TARGET"
chmod +x "$TARGET" 2>/dev/null || true
rm -f "$MARKER" "$STAGED" 2>/dev/null || true
if [ "$RELAUNCH" = "1" ]; then
  nohup "$TARGET" --post-update >/dev/null 2>&1 &
else
  "$TARGET" --refresh-shortcuts >/dev/null 2>&1 || true
fi
"#;
        Command::new("sh")
            .arg("-c")
            .arg(script)
            .arg("--")
            .arg(pid.to_string())
            .arg(&staged.staged_path)
            .arg(&current_exe)
            .arg(&marker)
            .arg(relaunch_flag)
            .spawn()
            .path(&current_exe)?;
    }

    Ok(())
}

/// Legacy direct-install entry point retained for compatibility.
#[allow(dead_code)]
pub async fn install(url: String, progress: Sender<GenericProgress>) -> Result<(), UpdateError> {
    _ = progress.send(GenericProgress {
        done: 1,
        total: 3,
        message: Some("Downloading update...".to_owned()),
        has_finished: false,
    });
    let asset_name = url
        .rsplit('/')
        .next()
        .unwrap_or("DragonLauncher-update.exe")
        .to_owned();
    let staged = download_to_staging(AvailableUpdate {
        tag: "latest".to_owned(),
        url,
        release_url: GITHUB_RELEASES_PAGE.to_owned(),
        asset_name,
        asset_size: 0,
        updated_at: String::new(),
    })
    .await?;
    _ = progress.send(GenericProgress {
        done: 3,
        total: 3,
        message: Some("Launching updated DragonLauncher...".to_owned()),
        has_finished: true,
    });
    apply_staged_update(&staged, true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArchiveKind {
    Zip,
    TarGz,
}

fn archive_kind(url: &str) -> Option<ArchiveKind> {
    let url_cmp = url
        .trim()
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .to_lowercase();
    if url_cmp.ends_with(".tar.gz") {
        Some(ArchiveKind::TarGz)
    } else if url_cmp.ends_with(".zip") {
        Some(ArchiveKind::Zip)
    } else {
        None
    }
}

const ERR_PREFIX: &str = "launcher update:\n";

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("{ERR_PREFIX}{0}")]
    Request(#[from] RequestError),
    #[error("{ERR_PREFIX}{0}")]
    Json(#[from] JsonError),
    #[error("{ERR_PREFIX}{0}")]
    Io(#[from] IoError),

    #[error("{ERR_PREFIX}zip extract error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("{ERR_PREFIX}tar.gz extract error: {0}")]
    TarGz(std::io::Error),
    #[error("{ERR_PREFIX}semver error: {0}")]
    SemverError(#[from] semver::Error),
    #[error("{ERR_PREFIX}tokio task join error: {0}")]
    Join(#[from] JoinError),

    #[error("{ERR_PREFIX}no Release entries found in launcher github")]
    NoReleases,
    #[error("no matching launcher update download found for your platform")]
    NoMatchingDownloadFound,
    #[error("{ERR_PREFIX}unknown file extension\n{0}")]
    UnknownFileExtension(String),
    #[error("{ERR_PREFIX}timed out while {0}")]
    Timeout(&'static str),
    #[error("{ERR_PREFIX}incomplete download (got {actual} bytes, expected {expected} bytes)")]
    IncompleteDownload { expected: u64, actual: u64 },
    #[error("{ERR_PREFIX}no usable release tag could be parsed (last seen: {0})")]
    InvalidVersionTag(String),
    #[error("{ERR_PREFIX}downloaded update did not contain the launcher executable at:\n{0:?}")]
    MissingExtractedExe(PathBuf),

    #[error("{ERR_PREFIX}could not get current exe path: {0}")]
    CurrentExeError(std::io::Error),
    #[allow(dead_code)]
    #[error("{ERR_PREFIX}could not convert OsStr to str: {0:?}")]
    OsStrToStr(Arc<OsStr>),
}

impl_3_errs_jri!(UpdateError, Json, Request, Io);

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    assets: Vec<GithubAsset>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

#[derive(Deserialize, Clone)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    updated_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_release_tags_and_skips_disabled() {
        assert_eq!(
            parse_release_tag("v0.5.4"),
            Some(semver::Version::new(0, 5, 4))
        );
        assert_eq!(
            parse_release_tag("v0.6"),
            Some(semver::Version::new(0, 6, 0))
        );
        assert_eq!(
            parse_release_tag("v0.6.0-a1b2c3d"),
            Some(semver::Version::new(0, 6, 0))
        );
        assert_eq!(parse_release_tag("v0.5.4-D"), None);
    }

    #[test]
    fn ignores_installer_asset_when_picking_download() {
        let assets = vec![
            GithubAsset {
                name: "DragonInstaller-v0.5.4-windows-x64.exe".to_owned(),
                browser_download_url: "https://example.com/installer.exe".to_owned(),
                size: 11_000_000,
                updated_at: String::new(),
            },
            GithubAsset {
                name: "DragonLauncher-v0.5.4-windows-x64.exe".to_owned(),
                browser_download_url: "https://example.com/launcher.exe".to_owned(),
                size: 30_000_000,
                updated_at: String::new(),
            },
            GithubAsset {
                name: "dragon_launcher_linux_x86_64.tar.gz".to_owned(),
                browser_download_url: "https://example.com/linux.tar.gz".to_owned(),
                size: 18_000_000,
                updated_at: String::new(),
            },
        ];
        if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            let picked = pick_platform_asset(&assets).unwrap();
            assert_eq!(picked.name, "DragonLauncher-v0.5.4-windows-x64.exe");
        } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            let picked = pick_platform_asset(&assets).unwrap();
            assert_eq!(picked.name, "dragon_launcher_linux_x86_64.tar.gz");
        }
    }
}
