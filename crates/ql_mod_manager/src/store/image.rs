use image::{ImageFormat, imageops::FilterType};
use ql_core::{IntoStringError, RequestError, download};
use std::io::Cursor;

#[derive(Clone)]
pub struct Output {
    pub url: String,
    pub image: Vec<u8>,
    pub is_svg: bool,
}

impl std::fmt::Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImageResult")
            .field("url", &self.url)
            .field("image", &format_args!("{} bytes", self.image.len()))
            .field("is_svg", &self.is_svg)
            .finish()
    }
}

/// Downloads full-scale images.
///
/// See [`get_icon`] if you just want icons,
/// as it scales them down for efficiency.
pub async fn get(url: String) -> Result<Output, String> {
    if url.is_empty() {
        return Err("url is empty".to_owned());
    }

    let image = download_icon(&url).await.strerr()?;
    let is_svg = looks_like_svg(&image, &url);

    Ok(Output { url, image, is_svg })
}

/// Longest-edge cap (px) for downloaded icons.
///
/// Icons are rendered at most 32 logical px (store list), 20 px
/// (description header) and 18 px (installed-mods list), so 128 px
/// keeps them sharp at 2x HiDPI scaling (32 * 2 = 64 physical px)
/// with headroom, while still avoiding multi-megapixel decodes /
/// GPU uploads for the 512px-4K icons some backends serve. The old
/// 40 px cap was *below* the physical size on any >=125% display,
/// so the renderer had to upscale it — visibly blurry.
pub const ICON_SIZE: u32 = 128;
pub const ICON_SIZE_F32: f32 = 128.0;

/// Downloads an icon and scales it down to at most
/// [`ICON_SIZE`] px on its longest edge (aspect ratio preserved).
pub async fn get_icon(url: String) -> Result<Output, String> {
    if url.is_empty() {
        return Err("url is empty".to_owned());
    }

    let mut is_svg = false;

    let image = {
        let bytes = download_icon(&url).await.strerr()?;
        is_svg = looks_like_svg(&bytes, &url);
        let is_gif = bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a");

        if is_svg || is_gif {
            bytes
        } else {
            resize_to_icon(&bytes).unwrap_or(bytes)
        }
    };

    Ok(Output { url, image, is_svg })
}

fn resize_to_icon(bytes: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(bytes).ok()?;
    if img.width().max(img.height()) <= ICON_SIZE {
        // Already small enough: keep the original bytes (no re-encode).
        return None;
    }
    // NOTE: non-square icons used to bail out here, shipping the full
    // multi-megapixel original to the renderer (slow decode/upload,
    // and poor GPU downscale => pixelated). `resize` preserves the
    // aspect ratio and fits within the ICON_SIZE x ICON_SIZE box,
    // so any shape is handled. Lanczos3 (not Triangle) so a large
    // downscale factor stays sharp instead of aliasing; this runs
    // once per icon inside the download task, off the UI thread.
    let resized = img.resize(ICON_SIZE, ICON_SIZE, FilterType::Lanczos3);
    let mut buf = Vec::with_capacity(ICON_SIZE as usize * ICON_SIZE as usize * 4);
    resized
        .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
        .ok()?;
    Some(buf)
}

/// Content-based SVG detection. The old `starts_with(b"<svg")` missed
/// SVGs served with an XML prolog (`<?xml ...?><svg .../>`), a BOM,
/// leading whitespace, or a doctype/comment, and a bare `.svg` URL
/// suffix misclassified raster bytes served from such a URL — both
/// cases cached an undecodable handle that stayed blank forever.
/// Raster magic and markup content are authoritative; the URL suffix
/// (query/fragment stripped, case-insensitive) is only a fallback.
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
        // Skip any XML prolog / comments / doctype before the root tag.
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
        Err(_) => {
            // WTF: Some pesky cloud provider might be
            // blocking the launcher because they think it's a bot.
            //
            // I understand people do this to protect
            // their servers but what this is doing is clearly
            // not malicious. We're just downloading some images :)
            download(url).user_agent_spoof().bytes().await?
        }
    })
}
