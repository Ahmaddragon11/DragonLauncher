use std::{
    collections::HashSet,
    sync::LazyLock,
    time::{Duration, Instant},
};

use crate::{
    JsonDownloadError, download,
    json::{V_1_12_2, V_A_1_0_15},
    pt,
};
use cfg_if::cfg_if;
use chrono::DateTime;
use serde::Deserialize;

const MANIFEST_CACHE_TTL: Duration = Duration::from_secs(20 * 60);

static MANIFEST: LazyLock<tokio::sync::RwLock<Option<(Instant, Manifest)>>> =
    LazyLock::new(|| tokio::sync::RwLock::new(None));

/// An official Minecraft version manifest
/// (list of all versions and their download links)
#[derive(Deserialize, Clone, Debug)]
pub struct Manifest {
    latest: Latest,
    pub versions: Vec<ManifestVersion>,
}

impl Manifest {
    /// Downloads a complete manifest by combining:
    /// - The authoritative up-to-date Mojang manifest (or ARM Linux fork)
    /// - Optional curated legacy entries from
    ///   [BetterJSONs](https://mcphackers.org/BetterJSONs/version_manifest_v2.json)
    ///   for pre-1.13 (`<= 1.12.2`) and special/April Fools versions.
    ///
    /// Caches the result for 20 minutes; use [`Manifest::download_fresh`] to bypass cache.
    ///
    /// # Errors
    /// Returns an error if the authoritative Mojang manifest cannot be downloaded or parsed.
    pub async fn download() -> Result<Manifest, JsonDownloadError> {
        {
            let guard = MANIFEST.read().await;
            if let Some((fetched_at, m)) = guard.as_ref()
                && fetched_at.elapsed() < MANIFEST_CACHE_TTL
            {
                return Ok(m.clone());
            }
        }
        Self::download_fresh().await
    }

    /// Downloads a fresh manifest bypassing the in-memory cache.
    pub async fn download_fresh() -> Result<Manifest, JsonDownloadError> {
        let manifest = Self::load().await?;
        *MANIFEST.write().await = Some((Instant::now(), manifest.clone()));
        Ok(manifest)
    }

    #[allow(unused)]
    async fn load() -> Result<Manifest, JsonDownloadError> {
        const ARM64: &str = "https://raw.githubusercontent.com/theofficialgman/piston-meta-arm64/refs/heads/main/mc/game/version_manifest_v2.json";
        const ARM32: &str = "https://raw.githubusercontent.com/theofficialgman/piston-meta-arm32/refs/heads/main/mc/game/version_manifest_v2.json";

        // Optional curated manifest for legacy (<= 1.12.2) and April Fools/special versions
        const OLDER_VERSIONS_JSON: &str =
            "https://mcphackers.org/BetterJSONs/version_manifest_v2.json";

        // Authoritative up-to-date official manifest
        cfg_if!(if #[cfg(feature = "simulate_linux_arm64")] { use ARM64 as NEWER_VERSIONS_JSON;
        } else if #[cfg(feature = "simulate_linux_arm32")] { use ARM32 as NEWER_VERSIONS_JSON;
        } else if #[cfg(all(target_os = "linux", target_arch = "aarch64"))] { use ARM64 as NEWER_VERSIONS_JSON;
        } else if #[cfg(all(target_os = "linux", target_arch = "arm"))] { use ARM32 as NEWER_VERSIONS_JSON;
        } else {
            const NEWER_VERSIONS_JSON: &str =
                "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
        });

        let old_req = download(OLDER_VERSIONS_JSON).uncached();
        let new_req = download(NEWER_VERSIONS_JSON).uncached();

        let (older_res, newer_res) = tokio::join!(old_req.json::<Self>(), new_req.json::<Self>());

        // Fallback to launchermeta.mojang.com if piston-meta transiently fails
        let newer_manifest = match newer_res {
            Ok(m) => m,
            Err(primary_err) => {
                if NEWER_VERSIONS_JSON.contains("piston-meta.mojang.com") {
                    match download(
                        "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json",
                    )
                    .uncached()
                    .json::<Self>()
                    .await
                    {
                        Ok(fallback) => fallback,
                        Err(_) => return Err(primary_err),
                    }
                } else {
                    return Err(primary_err);
                }
            }
        };

        let older_manifest = match older_res {
            Ok(m) => Some(m),
            Err(err) => {
                pt!("Optional BetterJSONs manifest unavailable, using official Mojang manifest only: {err}");
                None
            }
        };

        Ok(Self::merge(newer_manifest, older_manifest))
    }

    fn merge(newer_manifest: Manifest, older_manifest: Option<Manifest>) -> Manifest {
        let last_lwjgl2 =
            DateTime::parse_from_rfc3339(V_1_12_2).expect("statically known to be valid");

        let mut versions = Vec::with_capacity(
            newer_manifest.versions.len()
                + older_manifest.as_ref().map_or(0, |m| m.versions.len() / 2),
        );
        let mut seen_ids: HashSet<String> = HashSet::new();

        // 1. Always take ALL modern versions (> 1.12.2) directly from the authoritative
        //    Mojang manifest so official releases, snapshots, pre-releases, and RCs
        //    never disappear or get renamed/misclassified.
        for v in &newer_manifest.versions {
            if v.releaseTime > last_lwjgl2 && seen_ids.insert(v.id.clone()) {
                versions.push(v.clone());
            }
        }

        // 2. Overlay curated BetterJSONs entries for legacy versions (<= 1.12.2)
        //    and special / april-fools versions not already present.
        if let Some(older) = older_manifest {
            for v in older.versions {
                let is_legacy = v.releaseTime <= last_lwjgl2;
                let is_special = v.r#type == "april-fools" || v.r#type == "special";
                if !is_legacy && !is_special {
                    continue;
                }
                if !is_legacy && v.id.ends_with("-lwjgl3") {
                    continue;
                }
                if seen_ids.insert(v.id.clone()) {
                    versions.push(v);
                }
            }
        }

        // 3. Fill in any remaining legacy Mojang versions missing from BetterJSONs
        //    (e.g. 1.7.7, 1.7.3, 1.6.2, 1.0).
        for v in newer_manifest.versions {
            if seen_ids.insert(v.id.clone()) {
                versions.push(v);
            }
        }

        // Sort newest-first so latest releases/snapshots always appear at the top.
        versions.sort_by(|a, b| b.releaseTime.cmp(&a.releaseTime));

        // Authoritative latest.release from Mojang, falling back to newest release entry.
        let latest_release = if versions.iter().any(|v| v.id == newer_manifest.latest.release) {
            newer_manifest.latest.release
        } else {
            versions
                .iter()
                .find(|v| v.r#type == "release")
                .or_else(|| versions.first())
                .map(|v| v.id.clone())
                .unwrap_or(newer_manifest.latest.release)
        };

        Manifest {
            latest: Latest {
                release: latest_release,
            },
            versions,
        }
    }

    /// Looks up a version by its name.
    /// This searches for an *exact match*.
    #[must_use]
    pub fn find_name(&self, name: &str) -> Option<&ManifestVersion> {
        self.versions.iter().find(|n| n.id == name)
    }

    /// Gets the latest stable release
    ///
    /// This only returns a `None` if the .latest field's
    /// data is *wrong* (impossible normally, if you just
    /// [`Manifest::download`] it). So it's mostly safe
    /// to unwrap.
    #[must_use]
    pub fn get_latest_release(&self) -> Option<&ManifestVersion> {
        self.find_name(&self.latest.release)
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Latest {
    release: String,
    // snapshot: String, // NOTE: on some manifests this points to nonexistent versions, so guard against it
}

#[allow(non_snake_case)]
#[derive(Deserialize, Clone, Debug)]
pub struct ManifestVersion {
    pub id: String,
    pub r#type: String,
    pub url: String,
    // time: String,
    pub releaseTime: DateTime<chrono::FixedOffset>,
}

impl ManifestVersion {
    #[must_use]
    pub fn guess_if_supports_server(id: &str) -> bool {
        if id.starts_with("inf-") || id.starts_with("in-") || id.starts_with("pc-") {
            return false;
        }
        if let Some(name) = id.strip_prefix("c0.") {
            if name.contains("_st") || name.contains("-s") {
                return false;
            }
            if name.starts_with("0.11")
                || name.starts_with("0.12")
                || name.starts_with("0.13")
                || name.starts_with("0.14")
                || name.starts_with("0.15")
            {
                return false;
            }
        }
        true
    }

    #[must_use]
    #[allow(clippy::missing_panics_doc)] // will never panic
    pub fn supports_server(&self) -> bool {
        if !Self::guess_if_supports_server(&self.id) {
            return false;
        }

        if self.id.starts_with("a1.") {
            // Minecraft a1.0.15: Added multiplayer to alpha
            let a1_0_15 =
                DateTime::parse_from_rfc3339(V_A_1_0_15).expect("statically known to be valid");
            if self.releaseTime < a1_0_15 {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_ver(id: &str, ty: &str, ts: &str) -> ManifestVersion {
        ManifestVersion {
            id: id.to_owned(),
            r#type: ty.to_owned(),
            url: format!("https://example.com/{id}.json"),
            releaseTime: DateTime::parse_from_rfc3339(ts).unwrap(),
        }
    }

    #[test]
    fn merge_keeps_mojang_modern_versions_and_latest_release() {
        let mojang = Manifest {
            latest: Latest {
                release: "26.4".to_owned(),
            },
            versions: vec![
                mk_ver("26.4.1-rc-1", "snapshot", "2026-06-10T12:00:00+00:00"),
                mk_ver("26.4", "release", "2026-06-01T12:00:00+00:00"),
                mk_ver("26.3-snapshot-1", "snapshot", "2026-03-01T12:00:00+00:00"),
                mk_ver("1.12.2", "release", "2017-09-18T08:39:46+00:00"),
                mk_ver("1.7.7", "release", "2014-04-09T07:58:16+00:00"),
            ],
        };
        let betterjsons = Manifest {
            latest: Latest {
                release: "26.3-lwjgl3".to_owned(),
            },
            versions: vec![
                mk_ver("26.4-snap5", "release", "2026-06-05T12:00:00+00:00"),
                mk_ver("26.3-lwjgl3", "release", "2026-04-01T12:00:00+00:00"),
                mk_ver("25w14craftmine", "april-fools", "2025-04-01T12:00:00+00:00"),
                mk_ver("1.12.2", "release", "2017-09-18T08:39:46+00:00"),
                mk_ver("b1.7.3", "old_beta", "2011-07-08T00:00:00+00:00"),
            ],
        };

        let merged = Manifest::merge(mojang, Some(betterjsons));
        assert_eq!(merged.get_latest_release().unwrap().id, "26.4");
        assert!(merged.find_name("26.4").is_some());
        assert!(merged.find_name("26.4.1-rc-1").is_some());
        assert!(merged.find_name("26.3-snapshot-1").is_some());
        assert!(merged.find_name("25w14craftmine").is_some());
        assert!(merged.find_name("b1.7.3").is_some());
        assert!(merged.find_name("1.7.7").is_some());
        // Modern BetterJSONs renamed/lwjgl3 entries must not pollute the list
        assert!(merged.find_name("26.4-snap5").is_none());
        assert!(merged.find_name("26.3-lwjgl3").is_none());
    }
}
