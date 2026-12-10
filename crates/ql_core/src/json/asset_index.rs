use std::{collections::HashMap, path::Path};

use serde::{Deserialize, Serialize};

use crate::{DownloadFileError, IntoIoError, IoError, RequestError, download, err};

#[derive(Serialize, Deserialize)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Serialize, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
}

impl AssetObject {
    pub async fn download(&self, objects_path: &Path) -> Result<(), DownloadFileError> {
        const OBJECTS_URL: &str = "https://resources.download.minecraft.net";

        // The hash comes from a downloaded asset-index JSON. Slicing
        // `hash[0..2]` panics on short/non-ASCII-boundary strings, and
        // a hash containing `/` or `..` would escape `objects_path`.
        // Real SHA-1 hashes are hex, so require exactly that.
        if self.hash.len() < 2 || !self.hash.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(IoError::Io {
                error: std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("invalid asset hash: {:?}", self.hash),
                ),
                path: objects_path.to_owned(),
            }
            .into());
        }
        let obj_id = &self.hash[0..2];

        let obj_folder = objects_path.join(obj_id);
        tokio::fs::create_dir_all(&obj_folder)
            .await
            .path(&obj_folder)?;

        let obj_file_path = obj_folder.join(&self.hash);
        if let Ok(obj_file_metadata) = tokio::fs::metadata(&obj_file_path)
            .await
            .path(&obj_file_path)
        {
            if let Some(size) = self.size {
                if obj_file_metadata.len() == size as u64 {
                    return Ok(());
                }
            } else {
                return Ok(());
            }
        }

        let url = self
            .url
            .clone()
            .unwrap_or(format!("{OBJECTS_URL}/{obj_id}/{}", self.hash));
        let err = download(&url).path(&obj_file_path).await;

        match err {
            Ok(()) => {}
            Err(DownloadFileError::Request(RequestError::DownloadError { code, .. }))
                if code.as_u16() == 404 =>
            {
                err!("Error 404 for asset: {url}, skipping...");
            }
            Err(err) => Err(err)?,
        }

        Ok(())
    }
}
