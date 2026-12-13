use ql_core::{JsonDownloadError, ListEntry, ListEntryKind, json::Manifest};

/// Returns a list of every downloadable version of Minecraft.
/// Sources the list from multiple places (see [`Manifest`]).
///
/// # Errors
///
/// If [`Manifest`] couldn't be downloaded or parsed into JSON
pub async fn list_versions() -> Result<(Vec<ListEntry>, String), JsonDownloadError> {
    let manifest = Manifest::download().await?;
    Ok(manifest_to_entries(manifest))
}

/// Forces a fresh download of the Minecraft version manifest, bypassing the cache.
pub async fn list_versions_fresh() -> Result<(Vec<ListEntry>, String), JsonDownloadError> {
    let manifest = Manifest::download_fresh().await?;
    Ok(manifest_to_entries(manifest))
}

fn manifest_to_entries(manifest: Manifest) -> (Vec<ListEntry>, String) {
    let latest = manifest
        .get_latest_release()
        .or_else(|| manifest.versions.first())
        .map_or_default(|version| version.id.clone());

    (
        manifest
            .versions
            .into_iter()
            .map(|n| ListEntry {
                kind: ListEntryKind::calculate(&n.id, &n.r#type),
                supports_server: n.supports_server(),
                name: n.id,
            })
            .collect(),
        latest,
    )
}
