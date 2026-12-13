use image::{ImageFormat, imageops::FilterType};
use ql_core::{IntoStringError, LAUNCHER_CACHE_DIR, RequestError, download};
use std::{io::Cursor, path::PathBuf};

#[derive(Clone)]
pub struct Output {
    pub url: String,
    pub image: Vec<u8>,
    pub is_svg: bool,
    pub is_icon: bool,
}

impl std::fmt::Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImageResult")
            .field("url", &self.url)
            .field("image", &format_args!("{} bytes", self.image.len()))
            .field("is_svg", &self.is_svg)
            .field("is_icon", &self.is_icon)
            .finish()
    }
}

/// Longest-edge cap (px) for downloaded mod icons.
/// 96 px keeps 52–72 px cards sharp while cutting RGBA texture memory by ~44%.
pub const ICON_SIZE: u32 = 96;
pub const ICON_SIZE_F32: f32 = 96.0;

/// Longest-edge cap (px) for full-scale description/gallery images so 4K
/// screenshots do not consume 30+ MB of uncompressed RGBA memory each.
const FULL_IMAGE_MAX_SIZE: u32 = 1024;

fn url_hash_hex(url: &str) -> String {
    // Stable FNV-1a 64-bit hash for local disk cache filenames.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in url.as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn icon_cache_path(url: &str) -> PathBuf {
    LAUNCHER_CACHE_DIR
        .join("mod_icons")
        .join(format!("{}.bin", url_hash_hex(url)))
}

/// Downloads full-scale images (capped at 1024px longest edge to keep RAM low).
///
/// See [`get_icon`] if you just want icons,
/// as it scales them down and caches them on disk for efficiency.
pub async fn get(url: String) -> Result<Output, String> {
    if url.is_empty() {
        return Err("url is empty".to_owned());
    }

    let bytes = download_icon(&url).await.strerr()?;
    let is_svg = looks_like_svg(&bytes, &url);

    let image = if is_svg {
        bytes
    } else {
        let cloned = bytes.clone();
        tokio::task::spawn_blocking(move || resize_to_max(&cloned, FULL_IMAGE_MAX_SIZE))
            .await
            .ok()
            .flatten()
            .unwrap_or(bytes)
    };

    Ok(Output {
        url,
        image,
        is_svg,
        is_icon: false,
    })
}

/// Downloads an icon (checking the local disk cache first) and scales it down
/// to at most [`ICON_SIZE`] px on its longest edge (aspect ratio preserved).
pub async fn get_icon(url: String) -> Result<Output, String> {
    if url.is_empty() {
        return Err("url is empty".to_owned());
    }

    let cache_path = icon_cache_path(&url);
    if let Ok(cached) = tokio::fs::read(&cache_path).await
        && !cached.is_empty()
    {
        let is_svg = looks_like_svg(&cached, &url);
        return Ok(Output {
            url,
            image: cached,
            is_svg,
            is_icon: true,
        });
    }

    let bytes = download_icon(&url).await.strerr()?;
    let is_svg = looks_like_svg(&bytes, &url);

    let image = if is_svg {
        bytes
    } else {
        let cloned = bytes.clone();
        tokio::task::spawn_blocking(move || resize_to_max(&cloned, ICON_SIZE))
            .await
            .ok()
            .flatten()
            .unwrap_or(bytes)
    };

    // Persist compact icon to disk cache (best-effort) so scrolling back never re-downloads.
    if let Some(parent) = cache_path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let _ = tokio::fs::write(&cache_path, &image).await;

    Ok(Output {
        url,
        image,
        is_svg,
        is_icon: true,
    })
}

fn resize_to_max(bytes: &[u8], max_edge: u32) -> Option<Vec<u8>> {
    let img = image::load_from_memory(bytes).ok()?;
    if img.width().max(img.height()) <= max_edge {
        return None;
    }
    let resized = img.resize(max_edge, max_edge, FilterType::Lanczos3);
    let mut buf = Vec::with_capacity(8 * 1024);
    resized
        .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
        .ok()?;
    buf.shrink_to_fit();
    Some(buf)
}

/// Loads a local image file and downscales it to at most `max_edge` px on its
/// longest edge so screenshots and world icons never pin 30+ MB RGBA textures.
pub fn load_local_thumbnail(path: &std::path::Path, max_edge: u32) -> Option<Vec<u8>> {
    let bytes = std::fs::read(path).ok()?;
    if max_edge > 0 {
        if let Some(resized) = resize_to_max(&bytes, max_edge) {
            return Some(resized);
        }
    }
    Some(bytes)
}

/// Content-based SVG detection.
fn looks_like_svg(bytes: &[u8], url: &str) -> bool {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(b"\xff\xd8\xff")
        || bytes.starts_with(b"GIF87a")
        || bytes.starts_with(b"GIF89a")
        || bytes.starts_with(b"RIFF")
        || bytes.starts_with(b"BM")
    {
        return false;
    }
    let head_len = bytes.len().min(1024);
    let head = String::from_utf8_lossy(&bytes[..head_len]);
    let mut text = head.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with('<') {
        loop {
            if let Some(rest) = text.strip_prefix("<?") {
                match rest.find("?>") {
                    Some(end) => text = rest[end + 2..].trim_start(),
                    None => break,
                }
            } else if let Some(rest) = text.strip_prefix("<!--") {
                match rest.find("-->") {
                    Some(end) => text = rest[end + 3..].trim_start(),
                    None => break,
                }
            } else if let Some(rest) = text.strip_prefix("<!") {
                match rest.find('>') {
                    Some(end) => text = rest[end + 1..].trim_start(),
                    None => break,
                }
            } else {
                break;
            }
        }
        return text.starts_with("<svg");
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    path.to_lowercase().ends_with(".svg")
}

async fn download_icon(url: &str) -> Result<Vec<u8>, RequestError> {
    let download_with_agent = download(url).bytes().await;
    Ok(match download_with_agent {
        Ok(n) => n,
        Err(_) => download(url).user_agent_spoof().bytes().await?,
    })
}
