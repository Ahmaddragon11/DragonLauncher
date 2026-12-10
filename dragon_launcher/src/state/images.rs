use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use iced::{Task, widget};
use ql_mod_manager::store::image;

use crate::{menu_renderer::Element, state::Message};

macro_rules! sized {
    ( $e:expr, $w:expr, $h:expr ) => {{
        let mut e = $e;
        if let Some(s) = $w {
            e = e.width(s);
        }
        if let Some(s) = $h {
            e = e.height(s);
        }
        e.into()
    }};
}

#[derive(Default)]
pub struct ImageState {
    bitmap: HashMap<String, widget::image::Handle>,
    svg: HashMap<String, widget::svg::Handle>,
    /// URL -> when its download started. Entries older than the
    /// timeout in `task_get_imgs_to_load` are dropped: a failed
    /// download never reaches `insert_image` (the error handler only
    /// logs), so without expiry its URL stayed "in progress"
    /// forever and the icon stayed blank for the whole session.
    downloads_in_progress: HashMap<String, Instant>,
    /// A queue to request that an image be loaded.
    ///
    /// The `bool` represents whether it's a small
    /// icon or not.
    to_load: Mutex<HashMap<String, bool>>,
}

impl ImageState {
    pub fn insert_image(&mut self, image: image::Output) {
        // This URL's download has finished. It was previously never
        // removed from `downloads_in_progress`, so (a) the set grew
        // unboundedly and (b) after the cache-clear below evicted
        // the entry, `view()` re-queued it but
        // `task_get_imgs_to_load` refused to start a new download
        // (`insert` == false) — the icon stayed blank forever.
        self.downloads_in_progress.remove(&image.url);
        // Bound the in-memory caches: browsing many store pages otherwise
        // accumulates every icon for the whole session. Evict a quarter
        // of the entries at the cap (arbitrary order) instead of
        // clearing everything, which caused a visible-icon
        // flicker/re-download burst. Missing images are simply
        // re-queued by `view()`.
        if image.is_svg {
            // Only evict at the cap for a genuinely new entry:
            // refreshing an existing URL must not evict anything.
            if !self.svg.contains_key(&image.url) && self.svg.len() >= 256 {
                let mut kept = 0;
                self.svg.retain(|_, _| {
                    kept += 1;
                    kept % 4 != 0
                });
            }
            // `view()` checks bitmap first, so a stale entry in the other
            // map would shadow this fresher download forever.
            self.bitmap.remove(&image.url);
            let handle = widget::svg::Handle::from_memory(image.image);
            self.svg.insert(image.url, handle);
        } else {
            if !self.bitmap.contains_key(&image.url) && self.bitmap.len() >= 512 {
                let mut kept = 0;
                self.bitmap.retain(|_, _| {
                    kept += 1;
                    kept % 4 != 0
                });
            }
            self.svg.remove(&image.url);
            self.bitmap
                .insert(image.url, widget::image::Handle::from_bytes(image.image));
        }
    }

    pub fn task_get_imgs_to_load(&mut self) -> Vec<Task<Message>> {
        let mut tasks = Vec::new();

        // Expire stuck/failed downloads so their URLs can be
        // re-queued by `view()` (see `downloads_in_progress`).
        const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);
        self.downloads_in_progress
            .retain(|_, started| started.elapsed() < DOWNLOAD_TIMEOUT);

        // TODO: rewrite this to use do_jobs, may reduce memory usage
        // Throttle: start at most 16 downloads per call (this runs every
        // tick) instead of bursting every queued icon at once; the rest
        // stay queued for the next tick.
        let batch: Vec<(String, bool)> = {
            let mut to_load = self
                .to_load
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let keys: Vec<String> = to_load.keys().take(16).cloned().collect();
            keys.into_iter()
                .filter_map(|url| to_load.remove(&url).map(|is_icon| (url, is_icon)))
                .collect()
        };
        for (url, is_icon) in batch {
            if url.is_empty() {
                continue;
            }
            if self
                .downloads_in_progress
                .insert(url.clone(), Instant::now())
                .is_none()
            {
                tasks.push(if is_icon {
                    Task::perform(image::get_icon(url), Message::CoreImageDownloaded)
                } else {
                    Task::perform(image::get(url), Message::CoreImageDownloaded)
                });
            }
        }

        tasks
    }

    pub fn queue(&mut self, url: &str, is_icon: bool) {
        if url.is_empty() {
            return;
        }
        // Already downloading: `task_get_imgs_to_load` would drop a
        // duplicate request anyway, so don't churn the queue.
        if self.downloads_in_progress.contains_key(url) {
            return;
        }
        let mut to_load = self
            .to_load
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !to_load.contains_key(url) {
            to_load.insert(url.to_owned(), is_icon);
        }
    }

    pub fn view<'a>(&self, url: Option<&str>, w: Option<f32>, h: Option<f32>) -> Element<'a> {
        let Some(url) = url else {
            return sized!(widget::Column::new(), w, h);
        };
        if url.is_empty() {
            // Never queue "" — `view()` runs every frame and would
            // lock+insert it on every miss (drained empty each tick).
            return sized!(widget::Column::new(), w, h);
        }

        // "Small" == served by the downscaled icon path (<= the
        // 128px decode cap in ql_mod_manager). All mod-icon call
        // sites (32px store, 20px description, 18px manage list)
        // fall under this; full-size gallery/markdown images
        // (None or larger) still go through `image::get`.
        let is_small = |n| n <= image::ICON_SIZE_F32;
        let is_icon = w.is_some_and(is_small) && h.is_some_and(is_small);

        if let Some(handle) = self.bitmap.get(url) {
            // `filter_method(Linear)`: request bilinear sampling
            // explicitly (iced 0.13's default, stated here so the
            // intent is obvious). The real sharpness fix is the
            // decode-time Lanczos downscale to <=128px in
            // `ql_mod_manager::store::image::get_icon`: the renderer
            // then only shrinks ~128->18..32px (~4-7x) instead of
            // e.g. 1024->32px (~32x), where point sampling aliases
            // into a pixelated/mushy ("مشوشة") mess, and instead of
            // upscaling the old 40px cap on >=125% HiDPI displays.
            sized!(
                widget::image(handle.clone())
                    .content_fit(iced::ContentFit::ScaleDown)
                    .filter_method(widget::image::FilterMethod::Linear),
                w,
                h
            )
        } else if let Some(handle) = self.svg.get(url) {
            // SVGs are vector: rasterised by the renderer at the
            // drawn size, so no decode-time downscale/filter needed.
            sized!(widget::svg(handle.clone()), w, h)
        } else {
            // Cache miss. `view()` runs every frame for every visible
            // icon, so avoid allocating/locking when this URL is
            // already queued or in flight (previously this allocated
            // a fresh `String` and lock+insert on every miss).
            if !self.downloads_in_progress.contains_key(url) {
                let mut to_load = self
                    .to_load
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                if !to_load.contains_key(url) {
                    to_load.insert(url.to_owned(), is_icon);
                }
            }
            sized!(widget::Column::new(), w, h)
        }
    }
}
