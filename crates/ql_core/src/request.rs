use std::{
    path::PathBuf,
    sync::{LazyLock, OnceLock},
    time::Duration,
};

use futures::StreamExt;
use http_cache_reqwest::{CACacheManager, Cache, CacheMode, HttpCache, HttpCacheOptions};
use reqwest::Client;
use reqwest_middleware::{ClientBuilder, ClientWithMiddleware};
use tokio::io::AsyncWriteExt;
use tokio_util::io::StreamReader;

use crate::{
    DownloadFileError, IntoIoError, IntoJsonError, JsonDownloadError, LAUNCHER_CACHE_DIR,
    RequestError, retry,
};

pub static CLIENT: OnceLock<ClientWithMiddleware> = OnceLock::new();
pub static CLIENT_UNCACHED: LazyLock<Client> = LazyLock::new(build_client);

/// Builds an HTTP client that refuses to follow redirects to non-HTTPS
/// URLs (or past 10 redirects). Everything this launcher downloads is
/// code that gets executed (jars, natives, JDKs), so silently accepting
/// an `http://` downgrade via a redirect would be a TLS bypass.
#[must_use]
pub fn build_client() -> Client {
    Client::builder()
        .http2_adaptive_window(true)
        .connect_timeout(Duration::from_secs(15))
        .pool_idle_timeout(Duration::from_secs(90))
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
        .unwrap_or_else(|_| Client::new())
}

#[must_use]
pub fn build_middleware(path: PathBuf, cache: bool) -> ClientWithMiddleware {
    ClientBuilder::new(build_client())
        .with(Cache(HttpCache {
            mode: if cache {
                CacheMode::Default
            } else {
                CacheMode::NoStore
            },
            manager: CACacheManager::new(path, false),
            options: HttpCacheOptions::default(),
        }))
        .build()
}

macro_rules! populate_agent {
    ($self:ident, $get:ident) => {
        match $self.user_agent {
            UserAgentKind::None => {}
            UserAgentKind::Ql => {
                $get = $get.header(
                    "User-Agent",
                    "Ahmaddragon11/DragonLauncher (https://github.com/Ahmaddragon11/DragonLauncher)",
                );
            }
            UserAgentKind::Spoofed => {
                $get = $get.header(
                    "User-Agent",
                    "Mozilla/5.0 (X11; Linux x86_64; rv:148.0) Gecko/20100101 Firefox/148.0",
                );
            }
        }
    };
}

#[must_use]
pub struct DownloadRequest<'a> {
    url: &'a str,
    user_agent: UserAgentKind,
    cached: bool,
}

impl DownloadRequest<'_> {
    pub fn uncached(mut self) -> Self {
        self.cached = false;
        self
    }

    pub fn user_agent_spoof(mut self) -> Self {
        self.user_agent = UserAgentKind::Spoofed;
        self
    }

    pub fn user_agent_ql(mut self) -> Self {
        self.user_agent = UserAgentKind::Ql;
        self
    }

    async fn send(&self) -> Result<reqwest::Response, RequestError> {
        // Refuse plaintext HTTP up front: downloaded files are executed
        // as Java code/natives, so an `http://` URL (possibly supplied by
        // a modpack/version JSON) must never be fetched. Redirects to
        // `http://` are additionally blocked by `build_client`.
        match reqwest::Url::parse(self.url) {
            Ok(url) if url.scheme() == "https" => {}
            Ok(url) => {
                return Err(RequestError::Message(format!(
                    "Refusing to download over insecure URL (https required): {url}"
                )));
            }
            Err(_) => {
                return Err(RequestError::Message(format!(
                    "Invalid download URL: {}",
                    self.url
                )));
            }
        }

        let response = if self.cached {
            let mut get = CLIENT
                .get_or_init(|| build_middleware(LAUNCHER_CACHE_DIR.to_path_buf(), true))
                .get(self.url);
            populate_agent!(self, get);
            get.send().await?
        } else {
            let mut get = CLIENT_UNCACHED.get(self.url);
            populate_agent!(self, get);
            get.send().await?
        };

        check_for_success(&response)?;
        Ok(response)
    }

    pub async fn bytes(&self) -> Result<Vec<u8>, RequestError> {
        retry(|| async {
            let response = self.send().await?;
            Ok(response.bytes().await?.to_vec())
        })
        .await
    }

    pub async fn string(&self) -> Result<String, RequestError> {
        retry(|| async {
            let response = self.send().await?;
            Ok(response.text().await?)
        })
        .await
    }

    pub async fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, JsonDownloadError> {
        let json_raw = self.string().await?;
        if json_raw.is_empty() {
            return Err(JsonDownloadError::EmptyResponse(self.url.to_owned()));
        }
        Ok(serde_json::from_str(&json_raw).json(json_raw)?)
    }

    /// Downloads file directly to specified path, not storing it in memory.
    ///
    /// This uses `tokio` streams internally allowing for highly
    /// efficient downloading.
    ///
    /// # Errors
    /// - Error sending request
    /// - Request is rejected (HTTP status code)
    /// - Redirect loop detected
    /// - Redirect limit exhausted.
    pub async fn path(&self, path: impl AsRef<std::path::Path>) -> Result<(), DownloadFileError> {
        retry(|| async {
            let response = self.send().await?;

            let stream = response
                .bytes_stream()
                .map(|n| n.map_err(std::io::Error::other));
            let mut stream = StreamReader::new(stream);

            let path = path.as_ref();
            if let Some(parent) = path.parent()
                && !parent.is_dir()
            {
                tokio::fs::create_dir_all(&parent).await.path(parent)?;
            }

            let file = tokio::fs::File::create(&path).await.path(path)?;
            let mut writer = tokio::io::BufWriter::with_capacity(64 * 1024, file);
            tokio::io::copy(&mut stream, &mut writer)
                .await
                .map_err(|error| crate::IoError::FromUrl {
                    error,
                    path: path.to_owned(),
                    url: self.url.to_owned(),
                })?;
            writer.flush().await.path(path)?;
            Ok(())
        })
        .await
    }
}

enum UserAgentKind {
    None,
    Ql,
    Spoofed,
}

pub fn download(url: &str) -> DownloadRequest<'_> {
    DownloadRequest {
        url,
        user_agent: UserAgentKind::None,
        cached: true,
    }
}

pub fn check_for_success(r: &reqwest::Response) -> Result<(), RequestError> {
    if r.status().is_success() {
        Ok(())
    } else {
        Err(RequestError::DownloadError {
            code: r.status(),
            url: r.url().clone(),
        })
    }
}
