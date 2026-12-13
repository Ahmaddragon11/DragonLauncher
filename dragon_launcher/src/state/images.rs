use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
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

const MAX_ICONS: usize = 320;
const MAX_FULL_IMAGES: usize = 24;
const MAX_SVGS: usize = 128;

struct BitmapEntry {
    handle: widget::image::Handle,
    last_used: AtomicU64,
}

struct SvgEntry {
    handle: widget::svg::Handle,
    last_used: AtomicU64,
}

#[derive(Default)]
struct LoadQueue {
    order: VecDeque<(String, bool)>,
    seen: HashSet<String>,
}

impl LoadQueue {
    fn push(&mut self, url: &str, is_icon: bool) {
        if self.seen.insert(url.to_owned()) {
            self.order.push_back((url.to_owned(), is_icon));
        }
    }

    fn pop_batch(&mut self, max: usize) -> Vec<(String, bool)> {
        let mut out = Vec::with_capacity(max.min(self.order.len()));
        while out.len() < max
            && let Some((url, is_icon)) = self.order.pop_front()
        {
            self.seen.remove(&url);
            out.push((url, is_icon));
        }
        out
    }

    fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

#[derive(Default)]
pub struct ImageState {
    /// True-LRU cache for compact mod/project icons (<= 96px).
    icons: HashMap<String, BitmapEntry>,
    /// True-LRU cache for large description/gallery images (<= 1024px),
    /// cleared when leaving description views to keep RAM low.
    full_images: HashMap<String, BitmapEntry>,
    svg: HashMap<String, SvgEntry>,
    clock: AtomicU64,
    downloads_in_progress: HashMap<String, Instant>,
    to_load: Mutex<LoadQueue>,
}

impl ImageState {
    fn tick_clock(&self) -> u64 {
        self.clock.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn has_pending(&self) -> bool {
        let queue_non_empty = self
            .to_load
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
            == false;
        queue_non_empty || !self.downloads_in_progress.is_empty()
    }

    /// Releases large gallery/description images from memory when returning from
    /// a mod description screen, keeping compact icon cache intact.
    pub fn clear_full_images(&mut self) {
        self.full_images.clear();
    }

    fn evict_lru_bitmap(map: &mut HashMap<String, BitmapEntry>, cap: usize) {
        if map.len() < cap {
            return;
        }
        // Evict the oldest 15% strictly by `last_used` timestamp so currently
        // visible icons on screen are NEVER evicted.
        let remove_count = (cap / 6).max(1);
        let mut ages: Vec<(u64, String)> = map
            .iter()
            .map(|(k, v)| (v.last_used.load(Ordering::Relaxed), k.clone()))
            .collect();
        ages.sort_unstable_by_key(|(ts, _)| *ts);
        for (_, key) in ages.into_iter().take(remove_count) {
            map.remove(&key);
        }
    }

    fn evict_lru_svg(map: &mut HashMap<String, SvgEntry>, cap: usize) {
        if map.len() < cap {
            return;
        }
        let remove_count = (cap / 6).max(1);
        let mut ages: Vec<(u64, String)> = map
            .iter()
            .map(|(k, v)| (v.last_used.load(Ordering::Relaxed), k.clone()))
            .collect();
        ages.sort_unstable_by_key(|(ts, _)| *ts);
        for (_, key) in ages.into_iter().take(remove_count) {
            map.remove(&key);
        }
    }

    pub fn insert_image(&mut self, image: image::Output) {
        self.downloads_in_progress.remove(&image.url);
        let now = self.tick_clock();

        if image.is_svg {
            if !self.svg.contains_key(&image.url) {
                Self::evict_lru_svg(&mut self.svg, MAX_SVGS);
            }
            self.icons.remove(&image.url);
            self.full_images.remove(&image.url);
            let handle = widget::svg::Handle::from_memory(image.image);
            self.svg.insert(
                image.url,
                SvgEntry {
                    handle,
                    last_used: AtomicU64::new(now),
                },
            );
        } else if image.is_icon {
            if !self.icons.contains_key(&image.url) {
                Self::evict_lru_bitmap(&mut self.icons, MAX_ICONS);
            }
            self.svg.remove(&image.url);
            self.icons.insert(
                image.url,
                BitmapEntry {
                    handle: widget::image::Handle::from_bytes(image.image),
                    last_used: AtomicU64::new(now),
                },
            );
        } else {
            if !self.full_images.contains_key(&image.url) {
                Self::evict_lru_bitmap(&mut self.full_images, MAX_FULL_IMAGES);
            }
            self.svg.remove(&image.url);
            self.full_images.insert(
                image.url,
                BitmapEntry {
                    handle: widget::image::Handle::from_bytes(image.image),
                    last_used: AtomicU64::new(now),
                },
            );
        }
    }

    pub fn task_get_imgs_to_load(&mut self) -> Vec<Task<Message>> {
        let mut tasks = Vec::new();

        const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);
        self.downloads_in_progress
            .retain(|_, started| started.elapsed() < DOWNLOAD_TIMEOUT);

        // Keep at most 16 concurrent image tasks in flight so we never spike RAM/CPU.
        let available_slots = 16usize.saturating_sub(self.downloads_in_progress.len());
        if available_slots == 0 {
            return tasks;
        }

        let batch = {
            let mut to_load = self
                .to_load
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            to_load.pop_batch(available_slots)
        };

        for (url, is_icon) in batch {
            if url.is_empty() {
                continue;
            }
            if is_icon && (self.icons.contains_key(&url) || self.svg.contains_key(&url)) {
                continue;
            }
            if !is_icon && (self.full_images.contains_key(&url) || self.svg.contains_key(&url)) {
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
        if is_icon && (self.icons.contains_key(url) || self.svg.contains_key(url)) {
            return;
        }
        if !is_icon && (self.full_images.contains_key(url) || self.svg.contains_key(url)) {
            return;
        }
        if self.downloads_in_progress.contains_key(url) {
            return;
        }
        let mut to_load = self
            .to_load
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        to_load.push(url, is_icon);
    }

    pub fn view<'a>(&self, url: Option<&str>, w: Option<f32>, h: Option<f32>) -> Element<'a> {
        let Some(url) = url else {
            return sized!(widget::Column::new(), w, h);
        };
        if url.is_empty() {
            return sized!(widget::Column::new(), w, h);
        }

        let is_small = |n| n <= image::ICON_SIZE_F32;
        let is_icon = w.is_some_and(is_small) && h.is_some_and(is_small);

        let entry = if is_icon {
            self.icons.get(url).or_else(|| self.full_images.get(url))
        } else {
            self.full_images.get(url).or_else(|| self.icons.get(url))
        };

        if let Some(entry) = entry {
            entry.last_used.store(self.tick_clock(), Ordering::Relaxed);
            sized!(
                widget::image(entry.handle.clone())
                    .content_fit(iced::ContentFit::ScaleDown)
                    .filter_method(widget::image::FilterMethod::Linear),
                w,
                h
            )
        } else if let Some(entry) = self.svg.get(url) {
            entry.last_used.store(self.tick_clock(), Ordering::Relaxed);
            sized!(widget::svg(entry.handle.clone()), w, h)
        } else {
            if !self.downloads_in_progress.contains_key(url) {
                let mut to_load = self
                    .to_load
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                to_load.push(url, is_icon);
            }
            sized!(widget::Column::new(), w, h)
        }
    }
}
