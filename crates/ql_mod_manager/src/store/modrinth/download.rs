use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, mpsc::Sender},
};

use ql_core::{
    GenericProgress, Instance, InstanceConfigJson, RequestError, download, err, file_utils, info,
    json::VersionDetails, pt,
};

use crate::store::{
    DirStructure, ModError, ModId, QueryType, StoreBackendType, install_modpack,
    local_json::{ModConfig, ModIndex},
    modrinth::versions::ModVersion,
};

use super::info::ProjectInfo;

pub struct ModDownloader {
    instance: Instance,
    version: String,
    loader: Option<&'static str>,

    pub index: ModIndex,
    currently_installing_mods: HashSet<String>,
    pub info: HashMap<Arc<str>, ProjectInfo>,
    sender: Option<Sender<GenericProgress>>,
    dirs: DirStructure,
}

impl ModDownloader {
    pub async fn new(
        instance: &Instance,
        sender: Option<Sender<GenericProgress>>,
    ) -> Result<ModDownloader, ModError> {
        let version_json = VersionDetails::load(instance).await?;
        let config = InstanceConfigJson::read(instance).await?;
        let index = ModIndex::load(instance).await?;

        let loader = config
            .mod_type
            .not_vanilla()
            .map(ql_core::Loader::to_modrinth_str);
        Ok(ModDownloader {
            version: version_json.get_id().into_owned(),
            index,
            loader,
            currently_installing_mods: HashSet::new(),
            info: HashMap::new(),
            instance: instance.clone(),
            sender,

            dirs: DirStructure::new(instance.clone(), &version_json).await?,
        })
    }

    pub async fn basic(instance: &Instance) -> Result<ModDownloader, ModError> {
        let version_json = VersionDetails::load(instance).await?;
        let config = InstanceConfigJson::read(instance).await?;

        let loader = config
            .mod_type
            .not_vanilla()
            .map(ql_core::Loader::to_modrinth_str);

        Ok(ModDownloader {
            version: version_json.get_id().into_owned(),
            index: ModIndex::default(),
            loader,
            currently_installing_mods: HashSet::new(),
            info: HashMap::new(),
            instance: instance.clone(),
            sender: None,
            dirs: DirStructure::new(instance.clone(), &version_json).await?,
        })
    }

    pub async fn get_download_link(
        &self,
        id: &str,
        query_type: QueryType,
    ) -> Result<String, ModError> {
        let download_version = self.get_download_version(id, None, query_type).await?;

        if let Some(file) = download_version
            .files
            .iter()
            .find(|file| file.primary)
            .or_else(|| download_version.files.first())
        {
            Ok(file.url.clone())
        } else {
            Err(ModError::NoFilesFound)
        }
    }

    pub async fn download(
        &mut self,
        id: Arc<str>,
        dependent: Option<&str>,
        manually_installed: bool,
    ) -> Result<(), ModError> {
        self.ensure_not_cancelled(&id)?;
        let project_info = if let Some(n) = self.info.get(&id) {
            info!("Getting project info (name: {})", n.title);
            n.clone()
        } else {
            info!("Getting project info (id: {id})");
            let info = ProjectInfo::download(&id).await?;
            self.info.insert(id.clone(), info.clone());
            info
        };
        if self.mark_as_installed(&id, dependent, &project_info.title) {
            pt!("Already installed mod {id}, skipping.");
            return Ok(());
        }

        let query_type = QueryType::from_modrinth_str(&project_info.project_type).ok_or(
            ModError::UnknownProjectType(project_info.project_type.clone()),
        )?;

        if let QueryType::Mods | QueryType::ModPacks = query_type
            && !self.has_compatible_loader(&project_info)
        {
            if let Some(loader) = &self.loader {
                pt!("Mod {} doesn't support {loader}", project_info.title);
            } else {
                err!("Mod {} doesn't support unknown loader!", project_info.title);
            }
            if manually_installed {
                return Err(ModError::NoCompatibleVersionFound(
                    project_info.title.clone(),
                ));
            }
            return Ok(());
        }

        print_downloading_message(&project_info, dependent);
        self.ensure_not_cancelled(&id)?;
        let download_version = self
            .get_download_version(&id, Some(&project_info.title), query_type)
            .await?;

        let mut dependency_list = HashSet::new();
        if QueryType::ModPacks != query_type {
            pt!("Getting dependencies");
            self.download_dependencies(&id, &download_version, &mut dependency_list)
                .await?;
        }

        if !self.index.mods.contains_key(&ModId::Modrinth(id.clone())) {
            self.ensure_not_cancelled(&id)?;
            if let Some(primary_file) = download_version.files.iter().find(|file| file.primary) {
                self.download_file(query_type, primary_file).await?;
            } else {
                pt!("Didn't find primary file, checking secondary files...");
                for file in &download_version.files {
                    self.ensure_not_cancelled(&id)?;
                    self.download_file(query_type, file).await?;
                }
            }

            // Last checkpoint before recording the mod as installed: a
            // cancel requested mid-copy aborts here (the copied file is
            // left orphaned on disk, but the index stays consistent).
            self.ensure_not_cancelled(&id)?;
            self.add_mod_to_index(
                &project_info,
                &download_version,
                dependency_list,
                dependent,
                manually_installed,
                query_type,
            );
        }

        Ok(())
    }

    async fn download_dependencies(
        &mut self,
        id: &str,
        download_version: &ModVersion,
        dependency_list: &mut HashSet<ModId>,
    ) -> Result<(), ModError> {
        for dependency in &download_version.dependencies {
            let Some(ref dep_id) = dependency.project_id else {
                continue;
            };

            if dependency.dependency_type != "required" {
                pt!(
                    "Skipping dependency (not required: {}) {dep_id}",
                    dependency.dependency_type,
                );
                continue;
            }
            // Cancelling the parent also stops its dependency chain at
            // the next sibling; an in-flight dependency finishes first.
            self.ensure_not_cancelled(id)?;
            if dependency_list.insert(mid(dep_id)) {
                Box::pin(self.download(dep_id.clone(), Some(id), false)).await?;
            }
        }
        Ok(())
    }

    /// Cooperative cancellation checkpoint for background downloads.
    /// The flag is cleared by the caller when a download *starts*, so a
    /// stale flag from a previous attempt never aborts a fresh one.
    fn ensure_not_cancelled(&self, id: &str) -> Result<(), ModError> {
        if crate::rate_limiter::download_cancelled(id) {
            return Err(ModError::RequestError(RequestError::Message(format!(
                "{}: {id}",
                crate::rate_limiter::DOWNLOAD_CANCELLED_MESSAGE
            ))));
        }
        Ok(())
    }

    fn mark_as_installed(&mut self, id: &str, dependent: Option<&str>, name: &str) -> bool {
        if let Some(mod_info) = self.index.mods.get_mut(&mid(id)) {
            if let Some(dependent) = dependent {
                mod_info.dependents.insert(mid(dependent));
            } else {
                mod_info.manually_installed = true;
            }
            return true;
        }

        // Handling the same mod across multiple store backends
        if let Some(mod_info) = self.index.mods.values_mut().find(|n| &*n.name == name) {
            if let Some(dependent) = dependent {
                mod_info.dependents.insert(mid(dependent));
            } else {
                mod_info.manually_installed = true;
            }
            return true;
        }

        !self.currently_installing_mods.insert(id.to_owned())
    }

    fn has_compatible_loader(&self, project_info: &ProjectInfo) -> bool {
        if let Some(loader) = self.loader {
            if project_info.loaders.iter().any(|n| n == loader) {
                true
            } else {
                pt!(
                    "Skipping mod {}: No compatible loader found",
                    project_info.title
                );
                false
            }
        } else {
            true
        }
    }

    async fn get_download_version(
        &self,
        id: &str,
        title: Option<&str>,
        project_type: QueryType,
    ) -> Result<ModVersion, ModError> {
        pt!("Getting download info");
        let download_info = ModVersion::download(id).await?;

        let mut download_versions: Vec<ModVersion> = download_info
            .iter()
            .filter(|v| v.game_versions.contains(&self.version))
            .filter(|v| {
                if let Some(loader) = self.loader
                    && let QueryType::Mods | QueryType::ModPacks = project_type
                {
                    v.loaders.iter().any(|n| n == loader)
                } else {
                    true
                }
            })
            .cloned()
            .collect();

        // Sort by date published
        download_versions.sort_by_key(|a| a.date_published);

        let download_version =
            download_versions
                .into_iter()
                .next_back()
                .ok_or(ModError::NoCompatibleVersionFound(
                    title.map_or_else(|| Arc::from(id), Arc::from),
                ))?;

        Ok(download_version)
    }

    async fn download_file(
        &self,
        project_type: QueryType,
        file: &crate::store::ModFile,
    ) -> Result<(), ModError> {
        let Some(dir) = self.dirs.get(project_type) else {
            // It's a modpack!
            let QueryType::ModPacks = project_type else {
                return Ok(());
            };

            let bytes = file_utils::download_file_to_bytes(&file.url, true).await?;
            let incompatible = install_modpack(
                bytes,
                Some(file.filename.clone()),
                self.instance.clone(),
                self.sender.as_ref(),
            )
            .await
            .map_err(Box::new)?;
            debug_assert!(
                incompatible.is_some(),
                "invalid modpack downloaded from modrinth store!"
            );
            return Ok(());
        };

        // The filename comes from the Modrinth API response; confine it to
        // `dir` so a crafted name like "../../x.jar" cannot escape.
        let file_path = file_utils::safe_file_join(&dir, &file.filename).ok_or_else(|| {
            ModError::RequestError(RequestError::Message(format!(
                "Invalid file name in Modrinth response: {:?}",
                file.filename
            )))
        })?;
        download(&file.url).user_agent_ql().path(&file_path).await?;
        Ok(())
    }

    fn add_mod_to_index(
        &mut self,
        project_info: &ProjectInfo,
        download_version: &ModVersion,
        dependency_list: HashSet<ModId>,
        dependent: Option<&str>,
        manually_installed: bool,
        project_type: QueryType,
    ) {
        if project_type == QueryType::ModPacks {
            return;
        }
        let config = ModConfig {
            name: project_info.title.clone(),
            description: project_info.description.clone(),
            icon_url: project_info.icon_url.clone(),
            project_id: ModId::Modrinth(project_info.id.clone()),
            files: download_version.files.clone(),
            supported_versions: download_version.game_versions.clone(),
            dependencies: dependency_list,
            dependents: if let Some(dependent) = dependent {
                let mut set = HashSet::new();
                set.insert(mid(dependent));
                set
            } else {
                HashSet::new()
            },
            manually_installed,
            enabled: true,
            installed_version: download_version.version_number.clone(),
            version_release_time: download_version.date_published,
            project_source: StoreBackendType::Modrinth,
            project_type,
            project_type_extra: if let QueryType::ResourcePacks = project_type {
                Some(
                    if self.dirs.is_legacy {
                        "texturepacks"
                    } else {
                        "resourcepacks"
                    }
                    .to_owned(),
                )
            } else {
                None
            },
            extra: HashMap::new(),
        };

        self.index.mods.insert(mid(&project_info.id), config);
    }
}

fn print_downloading_message(project_info: &ProjectInfo, dependent: Option<&str>) {
    if let Some(dependent) = dependent {
        pt!(
            "Downloading {}: Dependency of {dependent}",
            project_info.title
        );
    } else {
        pt!("Downloading {}", project_info.title);
    }
}

fn mid(id: &str) -> ModId {
    ModId::Modrinth(Arc::from(id))
}
