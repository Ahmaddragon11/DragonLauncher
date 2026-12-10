use std::{
    collections::HashSet,
    ffi::OsStr,
    io::{Cursor, Write},
    path::{Component, MAIN_SEPARATOR, Path, PathBuf},
    sync::LazyLock,
};

use flate2::read::GzDecoder;
use reqwest::header::InvalidHeaderValue;
use serde::de::DeserializeOwned;
use thiserror::Error;
use walkdir::WalkDir;
use zip::{ZipArchive, ZipWriter, write::FileOptions};

use crate::{IntoIoError, JsonDownloadError, download, error::IoError};

/// The path to the DragonLauncher root folder.
///
/// This uses the current dir or executable location (portable mode)
/// if a `qldir.txt` is found, otherwise it uses the system data dir:
/// - `~/.local/share` on Linux
/// - `~/AppData/Roaming` on Windows
/// - `~/Library/Application Support` on macOS
///
/// Use [`get_launcher_dir`] for a non-panicking solution.
///
/// # Panics
/// - if data dir is not found
/// - if you're on an unsupported platform (other than Windows, Linux, macOS, Redox, any linux-like unix)
/// - if the launcher directory could not be created (permissions issue)
#[allow(clippy::doc_markdown)]
pub static LAUNCHER_DIR: LazyLock<PathBuf> = LazyLock::new(|| get_launcher_dir().unwrap());

/// The path to the DragonLauncher cache folder.
#[allow(clippy::doc_markdown)]
pub static LAUNCHER_CACHE_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| get_launcher_cache_dir().unwrap());

/// Returns the path to the DragonLauncher root folder.
///
/// This uses the current dir or executable location (portable mode)
/// if a `qldir.txt` is found, otherwise it uses the system data dir:
/// - `~/.local/share` on Linux
/// - `~/AppData/Roaming` on Windows
/// - `~/Library/Application Support` on macOS
///
/// # Errors
/// - if data dir is not found
/// - if you're on an unsupported platform (other than Windows, Linux, macOS, Redox, any linux-like unix)
/// - if the launcher directory could not be created (permissions issue)
#[allow(clippy::doc_markdown)]
pub fn get_launcher_dir() -> Result<PathBuf, IoError> {
    let launcher_directory = if let Ok(n) = std::env::var("QL_DIR").or(std::env::var("QLDIR")) {
        let path = PathBuf::from(n);
        std::fs::create_dir_all(&path).path(&path)?;
        canonicalize_s(&path)
    } else if let Some(n) = check_qlportable_file() {
        canonicalize_s(&n.path)
    } else {
        dirs::data_dir()
            .ok_or(IoError::LauncherDirNotFound)?
            .join("DragonLauncher")
    };

    std::fs::create_dir_all(&launcher_directory).path(&launcher_directory)?;
    Ok(launcher_directory)
}

/// Returns the path to the cache directory for downloadables for DragonLauncher.
///
/// This uses `dirs::cache_dir()` as the highest-priority choice:
/// - `$XDG_CACHE_HOME/DragonLauncher` or `$HOME/.cache/DragonLauncher` on Linux
/// - `$HOME/Library/Caches/DragonLauncher` on macOS
/// - `{FOLDERID_LocalAppData}\DragonLauncher` on Windows
///
/// If unavailable, this resorts to:
/// - `$LAUNCHER_DIR/downloads/cache`
///
/// # Errors
/// - if data dir is not found
/// - if you're on an unsupported platform (other than Windows, Linux, macOS, Redox, any linux-like unix)
/// - if the cache directory could not be created (permissions issue)
pub fn get_launcher_cache_dir() -> Result<PathBuf, IoError> {
    let cache_dir = dirs::cache_dir()
        .map(|n| n.join("DragonLauncher"))
        .filter(|n| *n != *LAUNCHER_DIR) // Don't want to accidentally put cache in our root dir
        .unwrap_or_else(|| LAUNCHER_DIR.join("downloads/cache"));

    std::fs::create_dir_all(&cache_dir).path(&cache_dir)?;
    Ok(cache_dir)
}

struct QlDirInfo {
    path: PathBuf,
}

fn line_and_body(input: &str) -> (String, String) {
    let mut lines = input.trim().lines();

    // Get the first line (if any)
    if let Some(first) = lines.next() {
        let rest = lines.collect::<Vec<_>>().join("\n");
        return (first.trim().to_owned(), rest);
    }

    (String::default(), String::default())
}

fn check_qlportable_file() -> Option<QlDirInfo> {
    const PORTABLE_FILENAME: &str = "qldir.txt";

    let places = [
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_owned)),
        std::env::current_dir().ok(),
        dirs::data_dir().map(|d| d.join("DragonLauncher")),
        dirs::config_dir().map(|d| d.join("DragonLauncher")),
    ];

    for (i, place) in places
        .into_iter()
        .enumerate()
        .filter_map(|(i, n)| n.map(|n| (i, n)))
    {
        let qldir_path = place.join(PORTABLE_FILENAME);
        let Ok(contents) = std::fs::read_to_string(&qldir_path) else {
            continue;
        };
        let (path, qldir_options) = line_and_body(&contents);

        let flags: HashSet<_> = qldir_options
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .collect();

        // Safety: At this specific moment, nothing else
        // would read/write these env vars. This function
        // is called at launcher startup on the main thread.
        unsafe {
            if flags.contains("i_vulkan") {
                std::env::set_var("WGPU_BACKEND", "vulkan");
            } else if flags.contains("i_opengl") {
                std::env::set_var("WGPU_BACKEND", "opengl");
            } else if flags.contains("i_directx") {
                std::env::set_var("WGPU_BACKEND", "dx12");
            } else if flags.contains("i_metal") {
                std::env::set_var("WGPU_BACKEND", "metal");
            }
        }

        let mut join_dir = !flags.contains("top");

        let path = if let Some(stripped) = path.strip_prefix("~")
            && let Some(home) = dirs::home_dir()
        {
            home.join(stripped)
        } else if path == "." {
            join_dir = false;
            place
        } else if path.is_empty() && i < 2 {
            place
        } else {
            PathBuf::from(&path)
        };

        return Some(if join_dir {
            QlDirInfo {
                path: path.join("DragonLauncher"),
            }
        } else {
            QlDirInfo { path }
        });
    }

    None
}

/// Returns whether the user is new to DragonLauncher,
/// i.e. whether they have never used the launcher before.
///
/// It checks whether the launcher directory does not exist.
#[must_use]
#[allow(clippy::doc_markdown)]
pub fn is_new_user() -> bool {
    let Some(data_directory) = dirs::data_dir() else {
        return false;
    };
    let launcher_directory = data_directory.join("DragonLauncher");
    !launcher_directory.exists()
}

/// Downloads a file from the given URL into a `String`.
///
/// # Arguments
/// - `url`: the URL to download from
/// - `user_agent`: whether to use the quantum launcher
///   user agent (required for modrinth)
///
/// # Errors
/// Returns an error if:
/// - Error sending request
/// - Request is rejected (HTTP status code)
/// - Redirect loop detected
/// - Redirect limit exhausted.
pub async fn download_file_to_string(url: &str, user_agent: bool) -> Result<String, RequestError> {
    let mut r = download(url);
    if user_agent {
        r = r.user_agent_ql();
    }
    r.string().await
}

/// Downloads a file from the given URL into a JSON.
///
/// More specifically, it tries to parse the contents
/// into anything implementing `serde::Deserialize`
///
/// # Arguments
/// - `url`: the URL to download from
/// - `user_agent`: whether to use the quantum launcher
///   user agent (required for modrinth)
///
/// # Errors
/// Returns an error if:
/// - Error sending request
/// - Request is rejected (HTTP status code)
/// - Redirect loop detected
/// - Redirect limit exhausted.
pub async fn download_file_to_json<T: DeserializeOwned>(
    url: &str,
    user_agent: bool,
) -> Result<T, JsonDownloadError> {
    let mut r = download(url);
    if user_agent {
        r = r.user_agent_ql();
    }
    r.json().await
}

/// Downloads a file from the given URL into a `Vec<u8>`.
///
/// # Arguments
/// - `url`: the URL to download from
/// - `user_agent`: whether to use the quantum launcher
///   user agent (required for modrinth)
///
/// # Errors
/// Returns an error if:
/// - Error sending request
/// - Request is rejected (HTTP status code)
/// - Redirect loop detected
/// - Redirect limit exhausted.
pub async fn download_file_to_bytes(url: &str, user_agent: bool) -> Result<Vec<u8>, RequestError> {
    let mut r = download(url);
    if user_agent {
        r = r.user_agent_ql();
    }
    r.bytes().await
}

const NETWORK_ERROR_MSG: &str = r"
- Check your internet connection
- Check if you are behind a firewall/proxy
- Try doing the action again

";

#[derive(Debug, Error)]
pub enum RequestError {
    #[error("Download Error (middleware): {0}")]
    MiddlewareError(#[from] reqwest_middleware::Error),
    #[error("Download Error (code {code}){NETWORK_ERROR_MSG}Url: {url}")]
    DownloadError {
        code: reqwest::StatusCode,
        url: reqwest::Url,
    },
    #[error("Network Request Error{NETWORK_ERROR_MSG}{0}\n\n{0:?}")]
    ReqwestError(#[from] reqwest::Error),
    #[error("Download Error (invalid header value){NETWORK_ERROR_MSG}")]
    InvalidHeaderValue(#[from] InvalidHeaderValue),
    #[error("{0}")]
    Message(String),
}

impl RequestError {
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            RequestError::DownloadError { code, url } => {
                format!("Download Error (code {code})\nUrl: {url}")
            }
            RequestError::ReqwestError(error) => format!("Network Request Error:\n{error}"),
            RequestError::InvalidHeaderValue(_) => {
                "Download Error: invalid header value".to_owned()
            }
            RequestError::MiddlewareError(error) => format!("Download error (middleware): {error}"),
            RequestError::Message(msg) => msg.clone(),
        }
    }
}

/// Sets the executable bit on a file.
///
/// This makes a file executable on Unix systems,
/// i.e. it can be run as a program.
///
/// # Errors
/// Returns an error if:
/// - the file does not exist
/// - the user doesn't have permission to read the file metadata
/// - the user doesn't have permission to change the file metadata
#[cfg(target_family = "unix")]
pub async fn set_executable(path: &Path) -> Result<(), IoError> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = tokio::fs::metadata(path).await.path(path)?.permissions();
    perms.set_mode(0o755); // rwxr-xr-x
    tokio::fs::set_permissions(path, perms).await.path(path)
}

/// Creates a symbolic link (i.e. the file at `dest` "points" to `src`,
/// accessing `dest` will actually access `src`)
///
/// # Errors
/// (depending on platform):
/// - If `dest` already exists
/// - If `src` doesn't exist
/// - If user doesn't have permission for `src`
/// - If the path is invalid (part of path is not a directory for example)
/// - Other niche stuff (Read only filesystem, Running out of disk space)
pub fn create_symlink(src: &Path, dest: &Path) -> Result<(), IoError> {
    #[cfg(windows)]
    use std::os::windows::fs as osfs;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(src, dest).path(src)
    }
    #[cfg(windows)]
    {
        if src.is_dir() {
            osfs::symlink_dir(src, dest).path(src)
        } else {
            osfs::symlink_file(src, dest).path(src)
        }
    }
}

/// Recursively copies the contents of
/// the `src` dir to the `dst` dir.
///
/// File structure:
/// ```txt
/// src/
///     a.txt
///     b.txt
///     c/
///         d.txt
/// ```
/// To
/// ```txt
/// dst/
///     a.txt
///     b.txt
///     c/
///         d.txt
/// ```
///
/// # Errors
/// - `src` doesn't exist
/// - `dst` already has a dir with the same name as a file
/// - User doesn't have permissions for `src`/`dst` access
pub async fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), IoError> {
    copy_dir_recursive_ext(src, dst, &[]).await?;
    Ok(())
}

/// Recursively copies the contents of
/// the `src` dir to the `dst` dir.
///
/// File structure:
/// ```txt
/// src/
///     a.txt
///     b.txt
///     c/
///         d.txt
/// ```
/// To
/// ```txt
/// dst/
///     a.txt
///     b.txt
///     c/
///         d.txt
/// ```
///
/// This function has a few extra
/// features compared to the non-ext one:
///
/// - Allows specifying exceptions for not copying.
/// - More coming in the future.
///
/// # Errors
/// - `src` doesn't exist
/// - `dst` already has a dir with the same name as a file
/// - User doesn't have permissions for `src`/`dst` access
pub async fn copy_dir_recursive_ext(
    src: &Path,
    dst: &Path,
    exceptions: &[PathBuf],
) -> Result<(), IoError> {
    if src.is_file() {
        tokio::fs::copy(src, dst).await.path(src)?;
        return Ok(());
    }
    if !exists(dst).await {
        tokio::fs::create_dir_all(dst).await.path(dst)?;
    }

    let mut dir = tokio::fs::read_dir(src).await.path(src)?;
    while let Ok(Some(entry)) = dir.next_entry().await {
        let path = entry.path();
        let dest_path = dst.join(entry.file_name());

        if exceptions.iter().any(|n| *n == path || path.starts_with(n)) {
            continue;
        }

        Box::pin(copy_dir_recursive_ext(&path, &dest_path, exceptions)).await?;
    }

    Ok(())
}

/// Reads all the entries from a directory into a `Vec<String>`.
/// This includes both files and folders.
///
/// # Errors
/// - `dir` doesn't exist
/// - User doesn't have access to `dir`
///
/// Additionally, this skips any file/folder names
/// that has broken encoding (not UTF-8 or ASCII).
pub async fn read_filenames_from_dir<P: AsRef<Path>>(dir: P) -> Result<Vec<DirItem>, IoError> {
    let dir: &Path = dir.as_ref();
    if !exists(dir).await {
        tokio::fs::create_dir_all(dir).await.path(dir)?;
        return Ok(Vec::new());
    }

    let mut entries = tokio::fs::read_dir(dir).await.dir(dir)?;
    let mut filenames = Vec::new();

    while let Some(entry) = entries.next_entry().await.map_err(|n| IoError::ReadDir {
        error: n.to_string(),
        parent: dir.to_owned(),
    })? {
        if let Some(name) = entry.file_name().to_str() {
            filenames.push(DirItem {
                name: name.to_owned(),
                is_file: entry.path().is_file(),
            });
        }
    }

    Ok(filenames)
}

#[derive(Debug, Clone)]
pub struct DirItem {
    pub name: String,
    pub is_file: bool,
}

/// Finds the first in the specified directory
/// that matches the criteria specified by the
/// input function.
///
/// It reads the directory's entries, passing
/// the path and name to the input function.
/// If `true` is returned then that entry's path
/// will be returned, else it continues searching.
///
/// The order in which it searches is platform and filesystem
/// dependent, so essentially **non-deterministic**.
pub async fn find_item_in_dir<F: FnMut(&Path, &str) -> bool>(
    parent_dir: &Path,
    mut f: F,
) -> Result<Option<PathBuf>, IoError> {
    let mut entries = tokio::fs::read_dir(parent_dir).await.path(parent_dir)?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if let Some(file_name) = path.file_name().and_then(OsStr::to_str)
            && f(&path, file_name)
        {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

/// Extract a ZIP archive to a directory
///
/// If `strip_toplevel` is true, this removes the common root directory
/// (matches old `zip-extract` behavior).
pub async fn extract_zip_archive<
    R: std::io::Read + std::io::Seek + Send + 'static,
    P: AsRef<Path>,
>(
    reader: R,
    extract_to: P,
    strip_toplevel: bool,
) -> Result<(), zip::result::ZipError> {
    extract_zip_archive_filtered(reader, extract_to, strip_toplevel, |_| true).await
}

/// Extract a ZIP archive to a directory
///
/// If `strip_toplevel` is true, this removes the common root directory
/// (matches old `zip-extract` behavior).
pub async fn extract_zip_archive_filtered<
    R: std::io::Read + std::io::Seek + Send + 'static,
    P: AsRef<Path>,
>(
    reader: R,
    extract_to: P,
    strip_toplevel: bool,
    filter: impl Fn(&Path) -> bool + Send + 'static,
) -> Result<(), zip::result::ZipError> {
    let archive = ZipArchive::new(reader)?;
    let extract_to = canonicalize_a(extract_to).await;

    tokio::task::spawn_blocking(move || {
        extract_zip_archive_blocking(archive, &extract_to, strip_toplevel, &filter)
    })
    .await
    .map_err(|n| zip::result::ZipError::Io(n.into()))??;

    Ok(())
}

/// Blocking zip extraction used by [`extract_zip_archive_filtered`].
///
/// Extracts manually instead of using `ZipArchive::extract` so that:
/// - the caller's `filter` actually excludes entries in both modes
///   (the old code passed it only as a root-dir-detection filter when
///   `strip_toplevel` was set, and ignored it entirely otherwise),
/// - symlink entries are never created, so a later entry cannot write
///   through a symlink planted by an earlier one,
/// - pre-existing symlinked ancestors of the destination are refused.
fn extract_zip_archive_blocking<R: std::io::Read + std::io::Seek, F: Fn(&Path) -> bool>(
    mut archive: ZipArchive<R>,
    extract_to: &Path,
    strip_toplevel: bool,
    filter: &F,
) -> Result<(), zip::result::ZipError> {
    use zip::result::ZipError;

    std::fs::create_dir_all(extract_to)?;

    let root_dir = if strip_toplevel {
        archive
            .root_dir(|p| zip::read::root_dir_common_filter(p) && filter(p))
            .ok()
            .flatten()
    } else {
        None
    };

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;

        // `enclosed_name` is `None` for absolute/`..` paths: skip those
        // entries entirely rather than letting them escape `extract_to`.
        let Some(enclosed) = file.enclosed_name() else {
            continue;
        };
        if !filter(&enclosed) {
            continue;
        }
        // Never create symlinks from an archive: a symlink entry followed
        // by a file entry underneath it is the classic zip-slip variant.
        if file.is_symlink() {
            continue;
        }

        let rel = match &root_dir {
            Some(root) => enclosed.strip_prefix(root).unwrap_or(&enclosed),
            None => &enclosed,
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err(ZipError::InvalidArchive("unsafe path in zip entry".into()));
        }

        let outpath = extract_to.join(rel);
        if let Some(parent) = outpath.parent() {
            std::fs::create_dir_all(parent)?;
            ensure_no_symlink_ancestors(extract_to, parent)?;
        }

        if file.is_dir() {
            std::fs::create_dir_all(&outpath)?;
            continue;
        }

        // Do not write through a pre-existing symlink at the destination.
        if std::fs::symlink_metadata(&outpath).is_ok_and(|m| m.file_type().is_symlink()) {
            std::fs::remove_file(&outpath)?;
        }

        let mut outfile = std::fs::File::create(&outpath)?;
        std::io::copy(&mut file, &mut outfile)?;

        #[cfg(unix)]
        if file.unix_mode().is_some_and(|mode| mode & 0o111 != 0) {
            use std::os::unix::fs::PermissionsExt;
            _ = outfile.set_permissions(std::fs::Permissions::from_mode(0o755));
        }
    }

    Ok(())
}

/// Returns an error if any existing component of `path` (relative to
/// `base`) is a symlink, so extraction cannot be redirected outside
/// `base` through a pre-existing link.
fn ensure_no_symlink_ancestors(base: &Path, path: &Path) -> Result<(), zip::result::ZipError> {
    if let Ok(rel) = path.strip_prefix(base) {
        let mut cur = base.to_path_buf();
        for component in rel.components() {
            if let Component::Normal(os) = component {
                cur.push(os);
                if std::fs::symlink_metadata(&cur).is_ok_and(|m| m.file_type().is_symlink()) {
                    return Err(zip::result::ZipError::InvalidArchive(
                        "zip entry would be extracted through a symlink".into(),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Joins `rel` onto `base`, returning `None` if `rel` is empty, absolute,
/// or contains any `..`/root/prefix component. Use this instead of
/// `base.join(untrusted)` for paths coming from network JSON, modpack
/// manifests or zip/tar entries.
#[must_use]
pub fn safe_join(base: &Path, rel: &Path) -> Option<PathBuf> {
    let mut out = base.to_path_buf();
    let mut any = false;
    for component in rel.components() {
        match component {
            Component::Normal(os) => {
                out.push(os);
                any = true;
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    any.then_some(out)
}

/// Joins a bare file name onto `dir`, discarding any directory components
/// in `name` (e.g. from a store API response). Returns `None` if `name`
/// has no usable final component.
#[must_use]
pub fn safe_file_join(dir: &Path, name: &str) -> Option<PathBuf> {
    let file_name = Path::new(name).file_name()?;
    if file_name.is_empty() || file_name == ".." {
        return None;
    }
    Some(dir.join(file_name))
}

pub async fn zip_directory_to_bytes<P: AsRef<Path>>(dir: P) -> std::io::Result<Vec<u8>> {
    let mut buffer = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(&mut buffer);

    let file_options = FileOptions::<()>::default().unix_permissions(0o755);
    let dir_options = FileOptions::<()>::default()
        .unix_permissions(0o755)
        .compression_method(zip::CompressionMethod::Stored);

    let dir = dir.as_ref();
    let base_path = dir;

    for entry in WalkDir::new(dir) {
        let entry = entry?;
        let path = entry.path();

        let relative_path = path
            .strip_prefix(base_path)
            .map_err(std::io::Error::other)?;
        let mut name_in_zip = relative_path.to_string_lossy().to_string();
        // .replace('\\', "/");

        if path.is_dir() {
            // Add directory entries with trailing slash (required for Java jar loading)
            if !name_in_zip.is_empty() {
                if !name_in_zip.ends_with(MAIN_SEPARATOR) {
                    name_in_zip.push(MAIN_SEPARATOR);
                }
                zip.start_file(name_in_zip, dir_options)?;
            }
        } else {
            // Add file
            zip.start_file(name_in_zip, file_options)?;
            let bytes = tokio::fs::read(path)
                .await
                .path(path)
                .map_err(std::io::Error::other)?;
            zip.write_all(&bytes)?;
        }
    }

    zip.finish()?;
    Ok(buffer.into_inner())
}

/// Used for moving the launcher dir from `.config` to `.local`.
/// Gets the old location of the launcher dir using the same methods as before the
/// migration so if the user have overwritten it using `$XGD_CONFIG_DIR` we don't lose track of it.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
#[must_use]
pub fn migration_legacy_launcher_dir() -> Option<PathBuf> {
    if check_qlportable_file().is_some() {
        return None;
    }
    Some(dirs::config_dir()?.join("DragonLauncher"))
}

/// Same as [`get_launcher_dir`] but doesn't create the folder if not found.
#[must_use]
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn migration_launcher_dir() -> Option<PathBuf> {
    if check_qlportable_file().is_some() {
        return None;
    }
    Some(dirs::data_dir()?.join("DragonLauncher"))
}

// ========
// This is one thing I find lacking in rust.
// See https://journal.stuffwithstuff.com/2015/02/01/what-color-is-your-function/
// for more info.

pub async fn canonicalize_a(p: impl AsRef<Path>) -> PathBuf {
    let p = p.as_ref();
    #[allow(unused_mut)]
    if let Ok(mut n) = tokio::fs::canonicalize(p).await {
        #[cfg(target_os = "windows")]
        {
            let s = n.to_string_lossy();
            if let Some(s) = s.strip_prefix("\\\\?\\") {
                n = PathBuf::from(s);
            }
        }
        n
    } else {
        p.to_owned()
    }
}

pub fn canonicalize_s(p: impl AsRef<Path>) -> PathBuf {
    let p = p.as_ref();
    #[allow(unused_mut)]
    if let Ok(mut n) = std::fs::canonicalize(p) {
        #[cfg(target_os = "windows")]
        {
            let s = n.to_string_lossy();
            if let Some(s) = s.strip_prefix("\\\\?\\") {
                n = PathBuf::from(s);
            }
        }
        n
    } else {
        p.to_owned()
    }
}

// ========

pub async fn exists(p: impl AsRef<Path>) -> bool {
    tokio::fs::try_exists(p).await.is_ok_and(|n| n)
}

/// Extracts a `.tar.gz` file from a `&[u8]` buffer into the given directory.
///
/// Entry paths are kept as-is (no top-level directory is stripped).
/// Entries that would escape `output_dir` (absolute paths, `..`
/// components, or paths through a symlink pointing outside) are
/// skipped by `tar`'s safe unpacking.
///
/// # Arguments
/// - `data`: A reference to the `.tar.gz` file as a byte slice.
/// - `output_dir`: Path to the directory where the contents will be extracted.
///
/// # Errors
/// - `std::io::Error` if the `.tar.gz` file was invalid.
pub fn extract_tar_gz(archive: &[u8], output_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(output_dir)?;

    // For extracting the `.gz`
    let decoder = GzDecoder::new(Cursor::new(archive));
    // For extracting the `.tar`
    let mut tar = tar::Archive::new(decoder);

    for entry in tar.entries()? {
        let mut entry = entry?;
        // `unpack_in` (unlike `unpack`) refuses to write outside
        // `output_dir` and validates symlink/hardlink targets.
        entry.unpack_in(output_dir)?;
    }

    Ok(())
}
