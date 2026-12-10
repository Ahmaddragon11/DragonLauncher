use std::path::Path;

use ql_core::{Instance, IoError, err};

use crate::store::{LocalMod, ModId, ModIndex, QueryType};

use super::ModError;

#[must_use]
pub fn flip_filename(name: &str) -> String {
    if let Some(n) = name.strip_suffix(".disabled") {
        n.to_owned()
    } else {
        format!("{name}.disabled")
    }
}

pub async fn toggle_mods_local(names: Vec<LocalMod>, instance: Instance) -> Result<(), ModError> {
    let mods_dir = instance.get_dot_minecraft_path().join("mods");

    for LocalMod(file, kind) in names {
        if !kind.is_toggleable() {
            continue;
        }
        let flipped = flip_filename(&file);
        let (Some(src), Some(dst)) = (
            ql_core::file_utils::safe_file_join(&mods_dir, &file),
            ql_core::file_utils::safe_file_join(&mods_dir, &flipped),
        ) else {
            continue;
        };
        rename_file(&src, &dst).await?;
    }
    Ok(())
}

pub async fn toggle_mods(ids: Vec<ModId>, instance: Instance) -> Result<(), ModError> {
    let mut index = ModIndex::load(&instance).await?;

    let dot_mc_dir = instance.get_dot_minecraft_path();
    let mods_dir = dot_mc_dir.join("mods");

    for id in ids {
        if let Some(info) = index.mods.get_mut(&id) {
            if info.project_type != QueryType::Mods {
                continue;
            }

            for file in &info.files {
                let (Some(enabled_path), Some(disabled_path)) = (
                    ql_core::file_utils::safe_file_join(&mods_dir, &file.filename),
                    ql_core::file_utils::safe_file_join(
                        &mods_dir,
                        &format!("{}.disabled", file.filename),
                    ),
                ) else {
                    continue;
                };

                if info.enabled {
                    rename_file(&enabled_path, &disabled_path).await?;
                } else {
                    rename_file(&disabled_path, &enabled_path).await?;
                }
            }
            info.enabled = !info.enabled;
        }
    }

    index.save(&instance).await?;
    Ok(())
}

async fn rename_file(a: &Path, b: &Path) -> Result<(), ModError> {
    if let Err(error) = tokio::fs::rename(a, b).await {
        if let std::io::ErrorKind::NotFound = error.kind() {
            err!("Cannot find file for renaming, skipping: {a:?} -> {b:?}");
        } else {
            return Err(IoError::Io {
                error,
                path: a.to_owned(),
            }
            .into());
        }
    }
    Ok(())
}
