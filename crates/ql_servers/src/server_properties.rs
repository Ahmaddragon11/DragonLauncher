use std::{collections::HashMap, fmt::Write};

use ql_core::{IntoIoError, IoError, LAUNCHER_DIR, sanitize_instance_name};

fn server_dir(server_name: &str) -> Option<std::path::PathBuf> {
    let name = sanitize_instance_name(server_name.to_owned());
    if name.is_empty() || name == "." || name == ".." {
        return None;
    }
    Some(LAUNCHER_DIR.join("servers").join(name))
}

pub struct ServerProperties {
    pub entries: HashMap<String, String>,
}

impl ServerProperties {
    #[must_use]
    pub async fn load(server_name: &str) -> Option<Self> {
        let server_dir = server_dir(server_name)?;
        let properties_file = server_dir.join("server.properties");
        let entries = tokio::fs::read_to_string(&properties_file).await.ok()?;

        let entries_map: HashMap<String, String> = entries
            .lines()
            .filter(|n| !n.starts_with('#'))
            .filter_map(|n| n.split_once('='))
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect();

        Some(Self {
            entries: entries_map,
        })
    }

    /// Saves the configuration to a server with name `server_name`,
    /// as a `server.properties` file.
    ///
    /// # Errors
    /// If server doesn't exist or user doesn't have permission to access server
    pub async fn save(&self, server_name: &str) -> Result<(), IoError> {
        let server_dir = server_dir(server_name).ok_or_else(|| IoError::Io {
            error: std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid server name"),
            path: LAUNCHER_DIR.join("servers"),
        })?;
        let properties_file = server_dir.join("server.properties");
        let mut properties_content = String::new();
        for (key, value) in &self.entries {
            _ = writeln!(properties_content, "{key}={value}");
        }
        tokio::fs::write(&properties_file, properties_content)
            .await
            .path(properties_file)?;
        Ok(())
    }
}
