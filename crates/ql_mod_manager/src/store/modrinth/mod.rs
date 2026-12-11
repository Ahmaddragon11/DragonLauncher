use std::{
    collections::HashSet,
    sync::{Arc, LazyLock, mpsc::Sender},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use chrono::DateTime;
use indexmap::IndexMap;
use info::ProjectInfo;
use ql_core::{GenericProgress, Instance, IntoJsonError, Loader, RequestError, pt};
use serde::{Deserialize, de::DeserializeOwned};
use versions::ModVersion;

use crate::{
    rate_limiter::{RATE_LIMITER, lock},
    store::{Category, ModId, QueryType, SearchMod, StoreBackendType, types::GalleryItem},
};

use super::{Backend, CurseforgeNotAllowed, ModError, Query, SearchResult};

mod download;
mod info;
mod search;
mod versions;

pub struct ModrinthBackend;

impl ModrinthBackend {
    /// Marker substring in the error returned when a background download
    /// is cancelled by the user (see `rate_limiter`). The UI matches on
    /// this to avoid surfacing a deliberate cancel as a failure.
    pub const DOWNLOAD_CANCELLED_MESSAGE: &str = crate::rate_limiter::DOWNLOAD_CANCELLED_MESSAGE;

    /// Ask a running background download of this Modrinth project to
    /// stop at its next checkpoint. `rate_limiter` is crate-private, so
    /// the UI reaches the registry through these wrappers.
    pub fn request_download_cancel(id: &str) {
        crate::rate_limiter::request_download_cancel(id);
    }

    /// Forget a cancellation request (download start/finish).
    pub fn clear_download_cancel(id: &str) {
        crate::rate_limiter::clear_download_cancel(id);
    }
}

/// Proper `User-Agent` for the Modrinth API (required by their API
/// etiquette; requests without one may be throttled/rejected).
const API_USER_AGENT: &str =
    "Ahmaddragon11/DragonLauncher (https://github.com/Ahmaddragon11/DragonLauncher)";
/// Per-attempt timeout for API requests. Previously search used the
/// shared core client with no timeout at all, so a stalled connection
/// hung the store in "loading" until the peer eventually gave up.
const API_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_ATTEMPTS: u32 = 4;

/// Shared Modrinth API client with connect/total timeouts, TCP
/// keepalive and a short pool-idle timeout. Reusing a pooled connection
/// the server has already closed is what surfaces as
/// `hyper::Error(Io, UnexpectedEof: peer closed connection without
/// sending TLS close_notify)`; the shorter idle timeout plus the
/// retry logic in [`fetch_text_with_retry`] absorb that transient.
static API_CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(API_TIMEOUT)
        .tcp_keepalive(Duration::from_secs(60))
        .pool_idle_timeout(Duration::from_secs(30))
        .user_agent(API_USER_AGENT)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.url().scheme() != "https" {
                attempt.error("Refusing redirect to non-HTTPS URL")
            } else if attempt.previous().len() > 10 {
                attempt.error("Too many redirects")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
});

pub(super) fn api_get(url: &str) -> reqwest::RequestBuilder {
    API_CLIENT.get(url)
}

/// Whether a reqwest failure is a transient transport problem worth
/// retrying (timeouts, resets, peer-closed connections), as opposed to
/// a permanent/config error.
fn is_transient_reqwest_error(error: &reqwest::Error) -> bool {
    if error.is_timeout() || error.is_connect() || error.is_request() || error.is_body() {
        return true;
    }
    // reqwest's `Display` hides the hyper cause, but the `Debug` form
    // carries e.g. `UnexpectedEof` / peer-closed-connection details.
    let debug = format!("{error:?}");
    let display = error.to_string();
    [
        "UnexpectedEof",
        "peer closed",
        "connection reset",
        "ConnectionReset",
        "BrokenPipe",
        "broken pipe",
        "timed out",
    ]
    .iter()
    .any(|&needle| debug.contains(needle) || display.contains(needle))
}

fn is_retryable_status(status: reqwest::StatusCode) -> bool {
    status.as_u16() == 408 || status.as_u16() == 429 || status.is_server_error()
}

/// 300ms, 600ms, 1.2s... plus up to 250ms of jitter, capped at 5s.
/// Every step exceeds the 200ms rate-limiter spacing.
fn retry_backoff(attempt: u32) -> Duration {
    let base_ms = 300u64.checked_shl(attempt.saturating_sub(1)).unwrap_or(300);
    let jitter_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| u64::from(d.subsec_millis()) % 250)
        .unwrap_or(0);
    Duration::from_millis((base_ms + jitter_ms).min(5_000))
}

fn retry_after_delay(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let value = headers.get(reqwest::header::RETRY_AFTER)?.to_str().ok()?;
    let secs: u64 = value.trim().parse().ok()?;
    Some(Duration::from_secs(secs.clamp(1, 5)))
}

fn friendly_request_error(error: &reqwest::Error) -> ModError {
    let detail = if error.is_timeout() {
        "The connection to Modrinth timed out"
    } else if error.is_connect() {
        "Couldn't connect to Modrinth"
    } else if error.is_status() {
        "Modrinth returned an error"
    } else {
        "The connection to Modrinth was interrupted"
    };
    let status = error
        .status()
        .map(|s| format!(" (HTTP {s})"))
        .unwrap_or_default();
    ModError::RequestError(RequestError::Message(format!(
        "{detail}{status}. Please check your internet connection and try again in a moment."
    )))
}

fn api_error_or_friendly(status: reqwest::StatusCode, text: &str) -> ModError {
    #[derive(Deserialize)]
    struct ErrorBody {
        error: String,
        description: String,
    }
    if let Ok(body) = serde_json::from_str::<ErrorBody>(text) {
        return ModError::ApiError {
            error_id: body.error,
            description: body.description,
        };
    }
    let hint = if status.as_u16() == 429 {
        "Modrinth is rate-limiting requests right now"
    } else if status.is_server_error() {
        "Modrinth is having trouble right now"
    } else {
        "Modrinth rejected the request"
    };
    ModError::RequestError(RequestError::Message(format!(
        "{hint} (HTTP {status}). Please try again in a moment."
    )))
}

/// GET `make_request()` with bounded retries: transient transport
/// failures and 408/429/5xx responses are retried with exponential
/// backoff + jitter (honouring `Retry-After`), everything else fails
/// fast with a clear, user-friendly message instead of a raw reqwest
/// debug dump. Callers keep applying the 200ms `RATE_LIMITER` spacing
/// before the first attempt of each logical request.
pub(super) async fn fetch_text_with_retry<F>(make_request: F) -> Result<String, ModError>
where
    F: Fn() -> reqwest::RequestBuilder,
{
    let mut attempt = 0;
    loop {
        attempt += 1;
        let last_attempt = attempt >= MAX_ATTEMPTS;

        let attempt_result: Result<
            (reqwest::StatusCode, Option<Duration>, String),
            (bool, ModError),
        > = async {
            let response = make_request()
                .header("User-Agent", API_USER_AGENT)
                .timeout(API_TIMEOUT)
                .send()
                .await
                .map_err(|e| (is_transient_reqwest_error(&e), friendly_request_error(&e)))?;
            let status = response.status();
            let retry_after = retry_after_delay(response.headers());
            let text = response
                .text()
                .await
                .map_err(|e| (is_transient_reqwest_error(&e), friendly_request_error(&e)))?;
            Ok((status, retry_after, text))
        }
        .await;

        match attempt_result {
            Ok((status, retry_after, text)) => {
                if status.is_success() {
                    return Ok(text);
                }
                if is_retryable_status(status) && !last_attempt {
                    let wait = retry_after.unwrap_or_else(|| retry_backoff(attempt));
                    tokio::time::sleep(wait).await;
                    continue;
                }
                return Err(api_error_or_friendly(status, &text));
            }
            Err((transient, err)) => {
                if transient && !last_attempt {
                    tokio::time::sleep(retry_backoff(attempt)).await;
                    continue;
                }
                return Err(err);
            }
        }
    }
}

pub(super) async fn fetch_json_with_retry<T, F>(make_request: F) -> Result<T, ModError>
where
    T: DeserializeOwned,
    F: Fn() -> reqwest::RequestBuilder,
{
    let text = fetch_text_with_retry(make_request).await?;
    Ok(serde_json::from_str(&text).json(text)?)
}

impl Backend for ModrinthBackend {
    async fn search(query: Query, offset: usize) -> Result<SearchResult, ModError> {
        RATE_LIMITER.lock().await;
        let instant = Instant::now();

        let res = search::do_request(&query, offset).await?;
        let reached_end = res.hits.len() < res.limit;

        let total_hits = (res.total_hits > 0).then_some(res.total_hits);
        let res = SearchResult {
            mods: res
                .hits
                .into_iter()
                .map(|entry| {
                    let raw_cats = if entry.display_categories.is_empty() {
                        entry.categories
                    } else {
                        entry.display_categories
                    };
                    let categories = raw_cats
                        .into_iter()
                        .map(|c| slug_to_nice_name(&c))
                        .collect();
                    SearchMod {
                        title: entry.title,
                        description: entry.description,
                        downloads: entry.downloads,
                        internal_name: entry.slug,
                        project_type: entry.project_type,
                        id: entry.project_id,
                        icon_url: entry.icon_url,
                        backend: StoreBackendType::Modrinth,
                        categories,
                        gallery: entry
                            .gallery
                            .into_iter()
                            .map(|url| GalleryItem {
                                url,
                                title: None,
                                description: None,
                            })
                            .collect(),
                        urls: Vec::new(),
                    }
                })
                .collect(),
            start_time: instant,
            backend: StoreBackendType::Modrinth,
            offset,
            reached_end,
            total_hits,
        };

        Ok(res)
    }

    async fn get_description(id: &str) -> Result<(ModId, String), ModError> {
        let info = ProjectInfo::download(id).await?;
        Ok((ModId::Modrinth(info.id), info.body))
    }

    async fn get_latest_version_date(
        id: &str,
        version: &str,
        loader: Loader,
    ) -> Result<(DateTime<chrono::FixedOffset>, String), ModError> {
        let download_info = ModVersion::download(id).await?;
        let version = version.to_owned();

        let mut download_versions: Vec<ModVersion> = download_info
            .iter()
            .filter(|v| v.game_versions.contains(&version))
            .filter(|v| {
                loader.is_vanilla()
                    || v.loaders.first().is_none_or(|n| n == "minecraft") // ?
                    || v.loaders.contains(&loader.to_modrinth_str().to_owned())
            })
            .cloned()
            .collect();

        download_versions.sort_by_key(|a| a.date_published);

        let download_version =
            download_versions
                .into_iter()
                .next_back()
                .ok_or(ModError::NoCompatibleVersionFound(
                    download_info.first().map_or_default(|n| n.name.clone()),
                ))?;

        Ok((
            download_version.date_published,
            download_version.version_number,
        ))
    }

    async fn download(
        id: &str,
        instance: &Instance,
        sender: Option<Sender<GenericProgress>>,
    ) -> Result<HashSet<CurseforgeNotAllowed>, ModError> {
        let _guard = lock().await;

        let mut downloader = download::ModDownloader::new(instance, sender).await?;
        ModrinthBackend::clear_download_cancel(id);
        downloader.download(Arc::from(id), None, true).await?;

        downloader.index.save(instance).await?;

        pt!("Finished");

        Ok(HashSet::new())
    }

    async fn download_bulk(
        ids: &[Arc<str>],
        instance: &Instance,
        ignore_incompatible: bool,
        set_manually_installed: bool,
        sender: Option<&Sender<GenericProgress>>,
    ) -> Result<HashSet<CurseforgeNotAllowed>, ModError> {
        let _guard = lock().await;

        let mut downloader = download::ModDownloader::new(instance, None).await?;
        let bulk_info = ProjectInfo::download_bulk(ids).await?;

        downloader
            .info
            .extend(bulk_info.into_iter().map(|n| (n.id.clone(), n)));

        let len = ids.len();

        for (i, id) in ids.iter().enumerate() {
            if let Some(sender) = &sender {
                _ = sender.send(GenericProgress {
                    done: i,
                    total: len,
                    message: downloader
                        .info
                        .get(id)
                        .map(|n| format!("Downloading mod: {}", n.title)),
                    has_finished: false,
                });
            }

            ModrinthBackend::clear_download_cancel(id);
            let result = downloader.download(id.clone(), None, true).await;
            if let Err(ModError::NoCompatibleVersionFound(name)) = &result
                && ignore_incompatible
            {
                pt!("No compatible version found for mod {name} ({id}), skipping...");
                continue;
            }
            result?;

            if set_manually_installed
                && let Some(config) = downloader.index.mods.get_mut(&ModId::Modrinth(id.clone()))
            {
                config.manually_installed = true;
            }
        }

        downloader.index.save(instance).await?;

        pt!("Finished");
        if let Some(sender) = &sender {
            _ = sender.send(GenericProgress::finished());
        }

        Ok(HashSet::new())
    }

    async fn get_categories(kind: super::QueryType) -> Result<Vec<Category>, ModError> {
        #[derive(Deserialize, Clone)]
        struct MCategory {
            name: String,
            project_type: String,
            header: String,
        }

        static CACHE: tokio::sync::OnceCell<Vec<MCategory>> = tokio::sync::OnceCell::const_new();

        let mcategories = CACHE
            .get_or_try_init(|| async {
                fetch_json_with_retry(|| api_get("https://api.modrinth.com/v2/tag/category")).await
            })
            .await?;
        let kind_str = kind.to_modrinth_str();

        let mut map: IndexMap<String, Vec<Category>> = IndexMap::new();
        for cat in mcategories.iter().filter(|n| n.project_type == kind_str) {
            let category = Category {
                name: slug_to_nice_name(&cat.name),
                slug: cat.name.clone(),
                children: Vec::new(),
                internal_id: None,
                is_usable: true,
            };
            match map.get_mut(&cat.header) {
                Some(n) => n.push(category),
                None => {
                    map.insert(cat.header.clone(), vec![category]);
                }
            }
        }

        Ok(if map.len() == 1 {
            map.into_iter().next().expect("len should be equal to 1").1
        } else {
            map.into_iter()
                .map(|(header, children)| Category {
                    name: slug_to_nice_name(&header),
                    slug: header,
                    children,
                    internal_id: None,
                    is_usable: false,
                })
                .collect()
        })
    }

    async fn get_info(id: &str) -> Result<SearchMod, ModError> {
        let mut info = ProjectInfo::download(id).await?;
        info.gallery.sort_by_key(|a| a.ordering);

        Ok(SearchMod {
            urls: info.build_urls(),
            title: info.title,
            description: info.description,
            downloads: info.downloads,
            internal_name: info.slug,
            project_type: info.project_type,
            id: info.id,
            icon_url: info.icon_url,
            backend: StoreBackendType::Modrinth,
            categories: info
                .categories
                .into_iter()
                .map(|c| slug_to_nice_name(&c))
                .collect(),
            gallery: info.gallery.into_iter().map(GalleryItem::from).collect(),
        })
    }

    async fn get_info_bulk(ids: &[Arc<str>]) -> Result<Vec<SearchMod>, ModError> {
        let infos = ProjectInfo::download_bulk(ids).await?;
        Ok(infos
            .into_iter()
            .map(|mut info| {
                info.gallery.sort_by_key(|a| a.ordering);
                SearchMod {
                    urls: info.build_urls(),
                    title: info.title,
                    description: info.description,
                    downloads: info.downloads,
                    internal_name: info.slug,
                    project_type: info.project_type,
                    id: info.id,
                    icon_url: info.icon_url,
                    backend: StoreBackendType::Modrinth,
                    categories: info
                        .categories
                        .into_iter()
                        .map(|c| slug_to_nice_name(&c))
                        .collect(),
                    gallery: info.gallery.into_iter().map(GalleryItem::from).collect(),
                }
            })
            .collect())
    }

    async fn get_download_link(
        instance: &Instance,
        id: &str,
        query_type: QueryType,
    ) -> Result<String, ModError> {
        let downloader = download::ModDownloader::basic(instance).await?;
        downloader.get_download_link(id, query_type).await
    }
}

pub fn slug_to_nice_name(slug: &str) -> String {
    slug.split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
