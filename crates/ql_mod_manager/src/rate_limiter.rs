use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex as StdMutex},
    time::{Duration, Instant},
};

use ql_core::info;
use tokio::sync::Mutex;

pub static RATE_LIMITER: LazyLock<RateLimiter> = LazyLock::new(RateLimiter::default);

pub async fn lock() -> tokio::sync::MutexGuard<'static, ()> {
    static MOD_DOWNLOAD_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
    // Download one mod at a time
    if let Ok(g) = MOD_DOWNLOAD_LOCK.try_lock() {
        g
    } else {
        info!("Another mod is already being installed... Waiting...");
        MOD_DOWNLOAD_LOCK.lock().await
    }
}

pub struct RateLimiter {
    last_executed: Mutex<Instant>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self {
            last_executed: Mutex::new(Instant::now() - Self::DELAY),
        }
    }
}

impl RateLimiter {
    // 200ms delay duration
    const DELAY: Duration = Duration::from_millis(200);

    pub async fn lock(&self) {
        let mut last_exec_time = self.last_executed.lock().await;
        let now = Instant::now();

        let elapsed = now.duration_since(*last_exec_time);

        if elapsed < Self::DELAY {
            let wait_duration = Self::DELAY - elapsed;
            tokio::time::sleep(wait_duration).await;
        }

        // Update the last execution time to now
        *last_exec_time = Instant::now();
    }
}

/// Marker contained in the error returned when a user cancels a
/// background mod download. The UI matches on this substring to treat
/// the abort as a deliberate action instead of a failure.
pub const DOWNLOAD_CANCELLED_MESSAGE: &str = "Mod download cancelled by user";

static CANCELLED_DOWNLOADS: LazyLock<StdMutex<HashSet<String>>> =
    LazyLock::new(|| StdMutex::new(HashSet::new()));

/// Ask the background downloader to stop the mod with this (Modrinth
/// project) id at its next checkpoint. Checks are cooperative: a file
/// already being copied finishes first, then the download aborts
/// before the mod index is written.
pub fn request_download_cancel(id: &str) {
    if let Ok(mut set) = CANCELLED_DOWNLOADS.lock() {
        set.insert(id.to_owned());
    }
}

/// Forget a cancellation request (on download start/finish), so a later
/// download of the same mod is not aborted by a stale flag.
pub fn clear_download_cancel(id: &str) {
    if let Ok(mut set) = CANCELLED_DOWNLOADS.lock() {
        set.remove(id);
    }
}

#[must_use]
pub fn download_cancelled(id: &str) -> bool {
    CANCELLED_DOWNLOADS
        .lock()
        .map(|set| set.contains(id))
        .unwrap_or(false)
}
