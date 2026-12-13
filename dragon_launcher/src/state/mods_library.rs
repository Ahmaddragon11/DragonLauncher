use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
};

use iced::Task;
use ql_core::{Instance, InstanceConfigJson, InstanceKind, LAUNCHER_DIR, Loader, json::VersionDetails};
use ql_mod_manager::store::{ModConfig, ModId, ModIndex, StoreBackendType};

use crate::{
    config::ModLibraryFolder,
    state::{AutoSaveKind, InfoMessage, Launcher, Message, State},
};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GlobalModInstanceRef {
    pub instance_name: String,
    pub instance_kind: InstanceKind,
    pub mc_version: String,
    pub loader: Loader,
    pub installed_version: String,
    pub jar_paths: Vec<PathBuf>,
    pub mod_id: Option<ModId>,
    pub mod_config: Option<ModConfig>,
}

#[derive(Debug, Clone)]
pub struct GlobalModEntry {
    /// Stable identifier used for folder membership & selection.
    pub key: String,
    pub name: String,
    pub icon_url: Option<String>,
    pub source: Option<StoreBackendType>,
    pub versions: Vec<String>,
    pub instances: Vec<GlobalModInstanceRef>,
}

#[derive(Debug, Clone)]
pub struct LibraryInstanceInfo {
    pub name: String,
    pub kind: InstanceKind,
    pub mc_version: String,
    pub loader: Loader,
}

#[derive(Debug, Clone)]
pub struct LibraryScanResult {
    pub mods: Vec<GlobalModEntry>,
    pub instances: Vec<LibraryInstanceInfo>,
}

#[derive(Debug, Clone)]
pub enum ModsLibraryMessage {
    Open,
    ScanFinished(Result<LibraryScanResult, String>),
    Refresh,
    SearchInput(String),
    SelectFolder(Option<String>),
    SelectUncategorized,
    ToggleSelectMod(String),
    SelectAllVisible,
    ClearSelection,

    NewFolderInput(String),
    CreateFolder,
    DeleteFolder(String),
    AssignSelectedToFolder(String),
    RemoveSelectedFromFolder(String),

    ToggleTargetInstance(String),
    CopySelectedToInstances,
    CopyFinished(Result<(usize, usize), String>),
    DismissInfo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryFolderFilter {
    All,
    Uncategorized,
    Folder(String),
}

pub struct MenuModsLibrary {
    pub ui_lang: String,
    pub loading: bool,
    pub mods: Vec<GlobalModEntry>,
    pub all_instances: Vec<LibraryInstanceInfo>,
    pub search: String,
    pub folder_filter: LibraryFolderFilter,
    pub selected_mods: HashSet<String>,
    pub target_instances: HashSet<String>,
    pub new_folder_name: String,
    pub is_copying: bool,
    pub info_message: Option<InfoMessage>,
}

impl MenuModsLibrary {
    pub fn new(ui_lang: String) -> Self {
        Self {
            ui_lang,
            loading: true,
            mods: Vec::new(),
            all_instances: Vec::new(),
            search: String::new(),
            folder_filter: LibraryFolderFilter::All,
            selected_mods: HashSet::new(),
            target_instances: HashSet::new(),
            new_folder_name: String::new(),
            is_copying: false,
            info_message: None,
        }
    }

    pub fn filtered_mods<'a>(&'a self, folders: &[ModLibraryFolder]) -> Vec<&'a GlobalModEntry> {
        let query = self.search.trim().to_lowercase();
        let all_categorized: HashSet<&str> = folders
            .iter()
            .flat_map(|f| f.mod_keys.iter().map(String::as_str))
            .collect();
        let active_folder_keys: Option<HashSet<&str>> = match &self.folder_filter {
            LibraryFolderFilter::Folder(id) => folders
                .iter()
                .find(|f| f.id == *id)
                .map(|f| f.mod_keys.iter().map(String::as_str).collect()),
            _ => None,
        };

        self.mods
            .iter()
            .filter(|m| match &self.folder_filter {
                LibraryFolderFilter::All => true,
                LibraryFolderFilter::Uncategorized => !all_categorized.contains(m.key.as_str()),
                LibraryFolderFilter::Folder(_) => active_folder_keys
                    .as_ref()
                    .is_some_and(|set| set.contains(m.key.as_str())),
            })
            .filter(|m| {
                query.is_empty()
                    || m.name.to_lowercase().contains(&query)
                    || m.versions.iter().any(|v| v.to_lowercase().contains(&query))
                    || m.instances
                        .iter()
                        .any(|i| i.instance_name.to_lowercase().contains(&query))
            })
            .collect()
    }
}

pub async fn scan_all_instances_mods() -> Result<LibraryScanResult, String> {
    let mut instances_info = Vec::new();
    let mut aggregated: BTreeMap<String, GlobalModEntry> = BTreeMap::new();

    for (subdir, kind) in [("instances", InstanceKind::Client), ("servers", InstanceKind::Server)] {
        let dir = LAUNCHER_DIR.join(subdir);
        let Ok(mut rd) = tokio::fs::read_dir(&dir).await else {
            continue;
        };

        let mut names = Vec::new();
        while let Ok(Some(entry)) = rd.next_entry().await {
            if entry.file_type().await.is_ok_and(|t| t.is_dir())
                && let Some(name) = entry.file_name().to_str()
            {
                names.push(name.to_owned());
            }
        }
        names.sort_unstable();

        for name in names {
            let instance = Instance::new(&name, kind);
            let Ok(cfg) = InstanceConfigJson::read(&instance).await else {
                continue;
            };
            let mc_version = VersionDetails::load(&instance)
                .await
                .map(|d| d.get_id().into_owned())
                .unwrap_or_else(|_| "?".to_owned());

            instances_info.push(LibraryInstanceInfo {
                name: name.clone(),
                kind,
                mc_version: mc_version.clone(),
                loader: cfg.mod_type,
            });

            let mods_dir = instance.get_dot_minecraft_path().join("mods");
            let mut indexed_files: HashSet<String> = HashSet::new();

            if let Ok(mod_index) = ModIndex::load(&instance).await {
                for (mod_id, mod_cfg) in mod_index.mods {
                    let mut jar_paths = Vec::new();
                    for file in &mod_cfg.files {
                        let base = file.filename.clone();
                        indexed_files.insert(base.clone());
                        indexed_files.insert(format!("{base}.disabled"));
                        let p1 = mods_dir.join(&base);
                        let p2 = mods_dir.join(format!("{base}.disabled"));
                        if p1.exists() {
                            jar_paths.push(p1);
                        } else if p2.exists() {
                            jar_paths.push(p2);
                        }
                    }

                    let key = format!(
                        "{}:{}",
                        match mod_cfg.project_source {
                            StoreBackendType::Curseforge => "cf",
                            StoreBackendType::Modrinth => "mr",
                        },
                        mod_id.get_internal_id()
                    );

                    let entry = aggregated.entry(key.clone()).or_insert_with(|| GlobalModEntry {
                        key,
                        name: mod_cfg.name.to_string(),
                        icon_url: mod_cfg.icon_url.clone(),
                        source: Some(mod_cfg.project_source),
                        versions: Vec::new(),
                        instances: Vec::new(),
                    });

                    if entry.icon_url.is_none() && mod_cfg.icon_url.is_some() {
                        entry.icon_url = mod_cfg.icon_url.clone();
                    }
                    let ver = mod_cfg.installed_version.clone();
                    if !ver.is_empty() && !entry.versions.contains(&ver) {
                        entry.versions.push(ver.clone());
                    }
                    entry.instances.push(GlobalModInstanceRef {
                        instance_name: name.clone(),
                        instance_kind: kind,
                        mc_version: mc_version.clone(),
                        loader: cfg.mod_type,
                        installed_version: ver,
                        jar_paths,
                        mod_id: Some(mod_id),
                        mod_config: Some(mod_cfg),
                    });
                }
            }

            // Also scan manually-dropped local .jar files not listed in mod_index.json
            if let Ok(mut mod_rd) = tokio::fs::read_dir(&mods_dir).await {
                while let Ok(Some(file_entry)) = mod_rd.next_entry().await {
                    let path = file_entry.path();
                    if !path.is_file() {
                        continue;
                    }
                    let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if indexed_files.contains(fname) {
                        continue;
                    }
                    let lower = fname.to_ascii_lowercase();
                    if !(lower.ends_with(".jar") || lower.ends_with(".jar.disabled")) {
                        continue;
                    }
                    let clean_name = fname
                        .trim_end_matches(".disabled")
                        .trim_end_matches(".jar")
                        .to_owned();
                    let key = format!("local:{}", clean_name.to_ascii_lowercase());
                    let entry = aggregated.entry(key.clone()).or_insert_with(|| GlobalModEntry {
                        key,
                        name: clean_name.clone(),
                        icon_url: None,
                        source: None,
                        versions: vec!["Local JAR".to_owned()],
                        instances: Vec::new(),
                    });
                    entry.instances.push(GlobalModInstanceRef {
                        instance_name: name.clone(),
                        instance_kind: kind,
                        mc_version: mc_version.clone(),
                        loader: cfg.mod_type,
                        installed_version: "Local JAR".to_owned(),
                        jar_paths: vec![path],
                        mod_id: None,
                        mod_config: None,
                    });
                }
            }
        }
    }

    let mut mods: Vec<GlobalModEntry> = aggregated.into_values().collect();
    mods.sort_by(|a, b| {
        b.instances
            .len()
            .cmp(&a.instances.len())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(LibraryScanResult {
        mods,
        instances: instances_info,
    })
}

pub async fn copy_mods_to_instances(
    mods_to_copy: Vec<GlobalModEntry>,
    targets: Vec<LibraryInstanceInfo>,
) -> Result<(usize, usize), String> {
    let mut copied_mods = 0usize;
    let target_count = targets.len();

    for target in targets {
        let inst = Instance::new(&target.name, target.kind);
        let target_mods_dir = inst.get_dot_minecraft_path().join("mods");
        tokio::fs::create_dir_all(&target_mods_dir)
            .await
            .map_err(|e| format!("Could not create mods dir for {}: {e}", target.name))?;

        let mut target_index = ModIndex::load(&inst).await.ok();
        let mut index_changed = false;

        for entry in &mods_to_copy {
            // Pick the best source instance ref: prefer matching MC version + loader, else first with existing jar
            let best_ref = entry
                .instances
                .iter()
                .find(|r| {
                    !r.jar_paths.is_empty()
                        && r.mc_version == target.mc_version
                        && r.loader == target.loader
                })
                .or_else(|| {
                    entry
                        .instances
                        .iter()
                        .find(|r| !r.jar_paths.is_empty() && r.mc_version == target.mc_version)
                })
                .or_else(|| entry.instances.iter().find(|r| !r.jar_paths.is_empty()));

            let Some(src_ref) = best_ref else {
                continue;
            };

            let mut any_copied = false;
            for src_path in &src_ref.jar_paths {
                let Some(fname) = src_path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                // Copy enabled jar name cleanly (strip .disabled suffix if present)
                let clean_fname = fname.strip_suffix(".disabled").unwrap_or(fname);
                let dst_path = target_mods_dir.join(clean_fname);
                if src_path == &dst_path {
                    continue;
                }
                tokio::fs::copy(src_path, &dst_path)
                    .await
                    .map_err(|e| format!("Failed copying {clean_fname} to {}: {e}", target.name))?;
                any_copied = true;
            }

            if any_copied {
                copied_mods += 1;
                if let (Some(idx), Some(mod_id), Some(mod_cfg)) =
                    (&mut target_index, &src_ref.mod_id, &src_ref.mod_config)
                {
                    let mut cloned_cfg = mod_cfg.clone();
                    cloned_cfg.enabled = true;
                    idx.mods.insert(mod_id.clone(), cloned_cfg);
                    index_changed = true;
                }
            }
        }

        if index_changed
            && let Some(mut idx) = target_index
        {
            let _ = idx.save(&inst).await;
        }
    }

    Ok((copied_mods, target_count))
}

impl Launcher {
    pub fn update_mods_library(&mut self, msg: ModsLibraryMessage) -> Task<Message> {
        let is_ar = self.config.c_language() == "ar";
        match msg {
            ModsLibraryMessage::Open => {
                self.state = State::ModsLibrary(Box::new(MenuModsLibrary::new(
                    self.config.c_language().to_owned(),
                )));
                return Task::perform(scan_all_instances_mods(), |r| {
                    Message::ModsLibrary(ModsLibraryMessage::ScanFinished(r))
                });
            }
            ModsLibraryMessage::Refresh => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.loading = true;
                }
                return Task::perform(scan_all_instances_mods(), |r| {
                    Message::ModsLibrary(ModsLibraryMessage::ScanFinished(r))
                });
            }
            ModsLibraryMessage::ScanFinished(res) => match res {
                Ok(data) => {
                    for m in data.mods.iter().take(40) {
                        if let Some(url) = m.icon_url.as_deref() {
                            self.images.queue(url, true);
                        }
                    }
                    if let State::ModsLibrary(menu) = &mut self.state {
                        menu.loading = false;
                        menu.mods = data.mods;
                        menu.all_instances = data.instances;
                    }
                    let tasks = self.images.task_get_imgs_to_load();
                    if !tasks.is_empty() {
                        return Task::batch(tasks);
                    }
                }
                Err(err) => {
                    if let State::ModsLibrary(menu) = &mut self.state {
                        menu.loading = false;
                        menu.info_message = Some(InfoMessage::error(err));
                    }
                }
            },
            ModsLibraryMessage::SearchInput(q) => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.search = q;
                }
            }
            ModsLibraryMessage::SelectFolder(id) => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.folder_filter = match id {
                        Some(f) => LibraryFolderFilter::Folder(f),
                        None => LibraryFolderFilter::All,
                    };
                }
            }
            ModsLibraryMessage::SelectUncategorized => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.folder_filter = LibraryFolderFilter::Uncategorized;
                }
            }
            ModsLibraryMessage::ToggleSelectMod(key) => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    if !menu.selected_mods.remove(&key) {
                        menu.selected_mods.insert(key);
                    }
                }
            }
            ModsLibraryMessage::SelectAllVisible => {
                let folders = self
                    .config
                    .persistent
                    .as_ref()
                    .map(|p| p.mod_library_folders.clone())
                    .unwrap_or_default();
                if let State::ModsLibrary(menu) = &mut self.state {
                    let keys: Vec<String> = menu
                        .filtered_mods(&folders)
                        .into_iter()
                        .map(|m| m.key.clone())
                        .collect();
                    for k in keys {
                        menu.selected_mods.insert(k);
                    }
                }
            }
            ModsLibraryMessage::ClearSelection => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.selected_mods.clear();
                }
            }
            ModsLibraryMessage::NewFolderInput(s) => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.new_folder_name = s;
                }
            }
            ModsLibraryMessage::CreateFolder => {
                let name = if let State::ModsLibrary(menu) = &mut self.state {
                    let trimmed = menu.new_folder_name.trim().to_owned();
                    menu.new_folder_name.clear();
                    trimmed
                } else {
                    String::new()
                };
                if !name.is_empty() {
                    let id = format!(
                        "fld_{}",
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis())
                            .unwrap_or(0)
                    );
                    self.config
                        .c_persistent()
                        .mod_library_folders
                        .push(ModLibraryFolder {
                            id: id.clone(),
                            name,
                            mod_keys: Vec::new(),
                        });
                    self.autosave.remove(&AutoSaveKind::LauncherConfig);
                    if let State::ModsLibrary(menu) = &mut self.state {
                        menu.folder_filter = LibraryFolderFilter::Folder(id);
                    }
                }
            }
            ModsLibraryMessage::DeleteFolder(id) => {
                self.config
                    .c_persistent()
                    .mod_library_folders
                    .retain(|f| f.id != id);
                self.autosave.remove(&AutoSaveKind::LauncherConfig);
                if let State::ModsLibrary(menu) = &mut self.state
                    && menu.folder_filter == LibraryFolderFilter::Folder(id)
                {
                    menu.folder_filter = LibraryFolderFilter::All;
                }
            }
            ModsLibraryMessage::AssignSelectedToFolder(folder_id) => {
                let selected: Vec<String> = if let State::ModsLibrary(menu) = &self.state {
                    menu.selected_mods.iter().cloned().collect()
                } else {
                    Vec::new()
                };
                if !selected.is_empty() {
                    let mut folder_name = String::new();
                    if let Some(folder) = self
                        .config
                        .c_persistent()
                        .mod_library_folders
                        .iter_mut()
                        .find(|f| f.id == folder_id)
                    {
                        folder_name = folder.name.clone();
                        for key in &selected {
                            if !folder.mod_keys.contains(key) {
                                folder.mod_keys.push(key.clone());
                            }
                        }
                    }
                    self.autosave.remove(&AutoSaveKind::LauncherConfig);
                    if let State::ModsLibrary(menu) = &mut self.state {
                        let msg = if is_ar {
                            format!("تمت إضافة {} إلى المجلد «{folder_name}»", selected.len())
                        } else {
                            format!("Added {} mod(s) to folder \"{folder_name}\"", selected.len())
                        };
                        menu.info_message = Some(InfoMessage::success(msg));
                    }
                }
            }
            ModsLibraryMessage::RemoveSelectedFromFolder(folder_id) => {
                let selected: HashSet<String> = if let State::ModsLibrary(menu) = &self.state {
                    menu.selected_mods.clone()
                } else {
                    HashSet::new()
                };
                if !selected.is_empty() {
                    if let Some(folder) = self
                        .config
                        .c_persistent()
                        .mod_library_folders
                        .iter_mut()
                        .find(|f| f.id == folder_id)
                    {
                        folder.mod_keys.retain(|k| !selected.contains(k));
                    }
                    self.autosave.remove(&AutoSaveKind::LauncherConfig);
                }
            }
            ModsLibraryMessage::ToggleTargetInstance(name) => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    if !menu.target_instances.remove(&name) {
                        menu.target_instances.insert(name);
                    }
                }
            }
            ModsLibraryMessage::CopySelectedToInstances => {
                let (mods_to_copy, targets) = if let State::ModsLibrary(menu) = &mut self.state {
                    if menu.is_copying
                        || menu.selected_mods.is_empty()
                        || menu.target_instances.is_empty()
                    {
                        return Task::none();
                    }
                    let mods_to_copy: Vec<GlobalModEntry> = menu
                        .mods
                        .iter()
                        .filter(|m| menu.selected_mods.contains(&m.key))
                        .cloned()
                        .collect();
                    let targets: Vec<LibraryInstanceInfo> = menu
                        .all_instances
                        .iter()
                        .filter(|i| menu.target_instances.contains(&i.name))
                        .cloned()
                        .collect();
                    menu.is_copying = true;
                    (mods_to_copy, targets)
                } else {
                    return Task::none();
                };
                return Task::perform(copy_mods_to_instances(mods_to_copy, targets), |r| {
                    Message::ModsLibrary(ModsLibraryMessage::CopyFinished(r))
                });
            }
            ModsLibraryMessage::CopyFinished(res) => match res {
                Ok((copied, inst_count)) => {
                    if let State::ModsLibrary(menu) = &mut self.state {
                        menu.is_copying = false;
                        let msg = if is_ar {
                            format!("تم نسخ {copied} مود إلى {inst_count} نسخة بنجاح!")
                        } else {
                            format!("Copied {copied} mod(s) to {inst_count} instance(s)!")
                        };
                        menu.info_message = Some(InfoMessage::success(msg));
                        menu.target_instances.clear();
                    }
                    return Task::perform(scan_all_instances_mods(), |r| {
                        Message::ModsLibrary(ModsLibraryMessage::ScanFinished(r))
                    });
                }
                Err(err) => {
                    if let State::ModsLibrary(menu) = &mut self.state {
                        menu.is_copying = false;
                        menu.info_message = Some(InfoMessage::error(err));
                    }
                }
            },
            ModsLibraryMessage::DismissInfo => {
                if let State::ModsLibrary(menu) = &mut self.state {
                    menu.info_message = None;
                }
            }
        }
        Task::none()
    }
}
