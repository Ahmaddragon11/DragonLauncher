use std::{collections::HashMap, time::Instant};

use iced::{Task, futures::executor::block_on, widget::scrollable::AbsoluteOffset};
use ql_core::{
    InstanceConfigJson, InstanceKind, IntoStringError, JsonFileError, err, json::VersionDetails,
};
use ql_mod_manager::store::{
    self, ModId, ModIndex, ModrinthBackend, Query, QueryType, SearchSort, StoreBackendType,
    get_description,
};

use crate::state::{
    InfoMessage, InstallModsMessage, Launcher, MenuCurseforgeManualDownload, MenuModsDownload,
    Message, ModCategoryState, ModOperation, State,
};

impl Launcher {
    pub fn update_install_mods(&mut self, message: InstallModsMessage) -> Task<Message> {
        let is_server = matches!(
            self.selected_instance.as_ref().map(|n| n.kind),
            Some(InstanceKind::Server)
        );

        match message {
            // A download the user deliberately cancelled is not a
            // failure: drop its progress entry and move on quietly.
            InstallModsMessage::DownloadComplete((id, Err(err)))
                if err.contains(ModrinthBackend::DOWNLOAD_CANCELLED_MESSAGE) =>
            {
                ModrinthBackend::clear_download_cancel(&id.get_internal_id());
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.mods_download_in_progress.remove(&id);
                }
                err!("{err}");
            }
            InstallModsMessage::LoadedDescription(Err(err))
            | InstallModsMessage::LoadedExtendedInfo(Err(err))
            | InstallModsMessage::IndexUpdated(Err(err)) => {
                self.set_error(err);
            }
            InstallModsMessage::UninstallComplete((id, Err(err))) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.mods_download_in_progress.remove(&id);
                    menu.info_message = Some(InfoMessage::error(err));
                } else {
                    self.set_error(err);
                }
            }
            InstallModsMessage::SearchResult(Err(err)) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    // Keep the store (and any results already on screen)
                    // open instead of yanking the user to a full-screen
                    // error: the loading view offers Retry, and the
                    // failure is shown inline.
                    menu.is_loading_continuation = false;
                    err!("{err}");
                    menu.info_message = Some(InfoMessage::error(err));
                } else {
                    self.set_error(err);
                }
            }
            InstallModsMessage::DownloadComplete((id, Err(err))) => {
                ModrinthBackend::clear_download_cancel(&id.get_internal_id());
                if let State::ModsDownload(menu) = &mut self.state {
                    let title = menu
                        .mods_download_in_progress
                        .remove(&id)
                        .map(|(t, _)| t)
                        .unwrap_or_else(|| id.get_internal_id());
                    let msg = if menu.ui_lang == "ar" {
                        format!("تعذّر تثبيت «{title}»: {err}")
                    } else {
                        format!("Couldn't install \"{title}\": {err}")
                    };
                    err!("{msg}");
                    menu.info_message = Some(InfoMessage::error(msg));
                } else {
                    // Finished (badly) in the background while the user
                    // was elsewhere: don't hijack their screen, show it
                    // on the main menu instead.
                    self.pending_info_message =
                        Some(InfoMessage::error(format!("A mod download failed. {err}")));
                }
            }

            InstallModsMessage::SearchResult(Ok(search)) => {
                let mut tasks = Vec::new();
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.is_loading_continuation = false;
                    menu.has_continuation_ended = search.reached_end;

                    if search.start_time > menu.latest_load && menu.backend == search.backend {
                        menu.latest_load = search.start_time;

                        if let Some(results) = &mut menu.results
                            && search.offset > 0
                        {
                            let old_len = results.mods.len();
                            results.mods.extend(search.mods);
                            if search.total_hits.is_some() {
                                results.total_hits = search.total_hits;
                            }
                            for m in results.mods.iter().skip(old_len).take(24) {
                                if let Some(url) = m.icon_url.as_deref() {
                                    self.images.queue(url, true);
                                }
                            }
                        } else {
                            for m in search.mods.iter().take(24) {
                                if let Some(url) = m.icon_url.as_deref() {
                                    self.images.queue(url, true);
                                }
                            }
                            menu.results = Some(search);
                            menu.scroll_offset = AbsoluteOffset::default();
                            tasks.push(iced::widget::scrollable::scroll_to(
                                iced::widget::scrollable::Id::new(
                                    "MenuModsDownload:main:mods_list",
                                ),
                                AbsoluteOffset::default(),
                            ));
                        }
                    }
                }
                tasks.extend(self.images.task_get_imgs_to_load());
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
            InstallModsMessage::Scrolled(viewport) => {
                let bounds_h = viewport.bounds().height;
                let total_height = viewport.content_bounds().height - (bounds_h * 2.0);
                let absolute_offset = viewport.absolute_offset();
                let scroll_px = absolute_offset.y;

                let mut tasks = Vec::new();
                if let State::ModsDownload(menu) = &mut self.state {
                    if menu.results.is_none() {
                        menu.has_continuation_ended = false;
                    }

                    menu.scroll_offset = absolute_offset;
                    if bounds_h > 0.0 {
                        menu.viewport_height = bounds_h;
                    }

                    // Proactively queue visible icons for the current scroll window
                    // so icons appear instantly without waiting for a background tick.
                    if let Some(results) = &menu.results {
                        let (cols, row_stride) = match menu.layout {
                            crate::config::ModStoreLayout::Single => (1usize, 126.0f32),
                            crate::config::ModStoreLayout::Two => (2usize, 148.0f32),
                            crate::config::ModStoreLayout::Three => (3usize, 224.0f32),
                        };
                        let first_row = (scroll_px / row_stride).floor().max(0.0) as usize;
                        let vis_rows = ((bounds_h.max(500.0) / row_stride).ceil() as usize) + 4;
                        let start_idx = first_row.saturating_sub(2) * cols;
                        let end_idx = ((first_row + vis_rows) * cols).min(results.mods.len());
                        for m in results.mods.get(start_idx..end_idx).unwrap_or_default() {
                            if let Some(url) = m.icon_url.as_deref() {
                                self.images.queue(url, true);
                            }
                        }
                    }

                    if (scroll_px > total_height)
                        && !menu.is_loading_continuation
                        && !menu.has_continuation_ended
                    {
                        menu.is_loading_continuation = true;

                        let offset = if let Some(results) = &menu.results {
                            results.offset + results.mods.len()
                        } else {
                            0
                        };
                        tasks.push(menu.search_store(is_server, offset));
                    }
                }
                tasks.extend(self.images.task_get_imgs_to_load());
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
            InstallModsMessage::Open => {
                if self.selected_instance.is_none() {
                    return Task::none();
                }
                match block_on(self.open_mods_store()) {
                    Ok(task) => return task,
                    Err(err) => self.set_error(err),
                }
            }
            InstallModsMessage::TickDesc(update_msg) => {
                if let State::ModsDownload(menu) = &mut self.state
                    && let Some(description) = &mut menu.description
                {
                    description.update(update_msg);
                }
            }
            InstallModsMessage::SearchInput(input) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.query = input;
                    // Debounce: typing fired a network search per keystroke.
                    // Schedule the search 250ms out and drop it if a newer
                    // keystroke has superseded this generation meanwhile.
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    let generation = menu.search_generation;
                    return Task::perform(
                        async move {
                            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                            generation
                        },
                        |token| InstallModsMessage::SearchAfterDelay(token).into(),
                    );
                }
            }
            InstallModsMessage::SearchAfterDelay(generation) => {
                if let State::ModsDownload(menu) = &mut self.state
                    && menu.search_generation == generation
                {
                    return menu.search_store(is_server, 0);
                }
            }
            InstallModsMessage::Click(i) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    let Some(results) = &menu.results else {
                        return Task::none();
                    };
                    let Some(hit) = results.mods.get(i) else {
                        return Task::none();
                    };
                    let backend = results.backend;
                    let id = ModId::from_pair(&hit.id, backend);
                    let needs_fetch = !menu.mod_descriptions.contains_key(&id);
                    menu.opened_mod = Some(i);
                    menu.reload_description(&mut self.images);
                    if needs_fetch {
                        let t1 = Task::perform(get_description(id.clone()), |n| {
                            InstallModsMessage::LoadedDescription(n.strerr()).into()
                        });
                        let id2 = id.clone();
                        let t2 = Task::perform(
                            async move { store::get_info(&id2).await },
                            move |n| {
                                let id = id.clone();
                                InstallModsMessage::LoadedExtendedInfo(
                                    n.strerr().map(move |n| (id, n)),
                                )
                                .into()
                            },
                        );
                        return Task::batch([t1, t2]);
                    }
                }
            }
            InstallModsMessage::BackToMainScreen => {
                self.images.clear_full_images();
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.opened_mod = None;
                    menu.description = None;
                    return iced::widget::scrollable::scroll_to(
                        iced::widget::scrollable::Id::new("MenuModsDownload:main:mods_list"),
                        menu.scroll_offset,
                    );
                }
            }
            InstallModsMessage::LoadedDescription(Ok((id, description))) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.mod_descriptions.insert(id, description);
                    menu.reload_description(&mut self.images);
                }
                let tasks = self.images.task_get_imgs_to_load();
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
            InstallModsMessage::LoadedExtendedInfo(Ok((id, info))) => {
                for g in &info.gallery {
                    self.images.queue(&g.url, false);
                }
                if let State::ModsDownload(menu) = &mut self.state
                    && let Some(res) = &mut menu.results
                {
                    for m in &mut res.mods {
                        // Fill in that mod's entry with extended info
                        if m.get_id() == id {
                            *m = info;
                            break;
                        }
                    }
                }
                let tasks = self.images.task_get_imgs_to_load();
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
            InstallModsMessage::Download(index) => {
                return self.mod_download(index);
            }
            InstallModsMessage::DownloadComplete((id, Ok(not_allowed))) => {
                let internal_id = id.get_internal_id();
                ModrinthBackend::clear_download_cancel(&internal_id);
                let mut reload_index_task = Task::none();
                if let State::ModsDownload(menu) = &mut self.state {
                    let title = menu.mods_download_in_progress.remove(&id).map(|(t, _)| t);
                    menu.recently_installed.insert(id.clone());
                    if let Some(title) = title {
                        let msg = if menu.ui_lang == "ar" {
                            format!("تم تثبيت «{title}» بنجاح")
                        } else {
                            format!("Installed \"{title}\"")
                        };
                        menu.info_message = Some(InfoMessage::success(msg));
                    }
                    if let Some(instance) = self.selected_instance.clone() {
                        reload_index_task = Task::perform(
                            async move { ModIndex::load(&instance).await },
                            |n| InstallModsMessage::IndexUpdated(n.strerr()).into(),
                        );
                    }
                } else if not_allowed.is_empty() {
                    let msg = if self.config.c_language() == "ar" {
                        format!("اكتمل تثبيت المود ({internal_id}) من المتجر.")
                    } else {
                        format!("Finished installing a mod ({internal_id}) from the store.")
                    };
                    self.pending_info_message = Some(InfoMessage::success(msg));
                }

                if not_allowed.is_empty() {
                    return reload_index_task;
                }
                self.state = State::CurseforgeManualDownload(MenuCurseforgeManualDownload {
                    not_allowed,
                    delete_mods: true,
                });
            }
            InstallModsMessage::IndexUpdated(Ok(idx)) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.mod_index = idx;
                }
            }

            InstallModsMessage::ChangeBackend(backend) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.backend = backend;
                    menu.results = None;
                    menu.latest_load = Instant::now();
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    menu.scroll_offset = AbsoluteOffset::default();
                    menu.categories.reset();

                    return Task::batch([menu.search_store(is_server, 0), menu.load_categories()]);
                }
            }
            InstallModsMessage::ChangeQueryType(query) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.query_type = query;
                    menu.results = None;
                    menu.latest_load = Instant::now();
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    menu.scroll_offset = AbsoluteOffset::default();
                    menu.categories.reset();

                    return Task::batch([menu.search_store(is_server, 0), menu.load_categories()]);
                }
            }
            InstallModsMessage::ChangeSort(sort) => {
                if let State::ModsDownload(menu) = &mut self.state
                    && menu.sort != sort
                {
                    menu.sort = sort;
                    menu.results = None;
                    menu.latest_load = Instant::now();
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    menu.scroll_offset = AbsoluteOffset::default();
                    return menu.search_store(is_server, 0);
                }
            }
            InstallModsMessage::ChangeLayout(layout) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.layout = layout;
                }
                self.config.c_persistent().mod_store_layout = layout;
                self.autosave
                    .remove(&crate::state::AutoSaveKind::LauncherConfig);
            }

            InstallModsMessage::CategoriesLoaded(res) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.categories.categories = res;
                }
            }
            InstallModsMessage::CategoriesToggle(slug) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.categories.toggle(&slug);
                    menu.latest_load = Instant::now();
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    return menu.search_store(is_server, 0);
                }
            }

            InstallModsMessage::CategoriesUseAll(b) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.categories.use_all = b;
                    menu.latest_load = Instant::now();
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    return menu.search_store(is_server, 0);
                }
            }
            InstallModsMessage::ForceOpenSource(b) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.force_open_source = b;
                    menu.latest_load = Instant::now();
                    menu.search_generation = menu.search_generation.wrapping_add(1);
                    return menu.search_store(is_server, 0);
                }
            }

            InstallModsMessage::CancelModpackConfirm => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.pending_modpack_confirm = None;
                }
            }
            InstallModsMessage::DismissInfoMessage => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.info_message = None;
                }
            }

            InstallModsMessage::InstallModpack(id) => {
                let Some(selected_instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                // Keep the user right inside the store (preserving QueryType::ModPacks,
                // backend, search results, and scroll position!).
                ModrinthBackend::clear_download_cancel(&id.get_internal_id());
                if let State::ModsDownload(menu) = &mut self.state {
                    let title = menu
                        .pending_modpack_confirm
                        .take()
                        .and_then(|(pending_id, t)| (pending_id == id).then_some(t))
                        .or_else(|| {
                            menu.results.as_ref().and_then(|res| {
                                res.mods
                                    .iter()
                                    .find(|m| m.get_id() == id)
                                    .map(|m| m.title.clone())
                            })
                        })
                        .unwrap_or_else(|| id.get_internal_id());

                    if menu.mods_download_in_progress.contains_key(&id) {
                        return Task::none();
                    }
                    menu.mods_download_in_progress
                        .insert(id.clone(), (title, ModOperation::Downloading));
                }

                let id_for_msg = id.clone();
                return Task::perform(
                    async move { store::download_mod(&id, &selected_instance, None).await },
                    move |n| {
                        InstallModsMessage::DownloadComplete((id_for_msg.clone(), n.strerr()))
                            .into()
                    },
                );
            }
            InstallModsMessage::Uninstall(index) => {
                let Some(selected_instance) = self.selected_instance.clone() else {
                    return Task::none();
                };
                let State::ModsDownload(menu) = &mut self.state else {
                    return Task::none();
                };
                let Some(results) = &menu.results else {
                    return Task::none();
                };
                let Some(hit) = results.mods.get(index) else {
                    err!("Couldn't uninstall mod: Index out of range");
                    return Task::none();
                };

                let mod_id = ModId::from_pair(&hit.id, results.backend);

                // If installed from the other store under the same name, find its actual ModId
                let actual_id = if menu.mod_index.mods.contains_key(&mod_id) {
                    mod_id.clone()
                } else if let Some((existing_id, _)) = menu
                    .mod_index
                    .mods
                    .iter()
                    .find(|(_, cfg)| cfg.name == hit.title)
                {
                    existing_id.clone()
                } else {
                    mod_id.clone()
                };

                if menu.mods_download_in_progress.contains_key(&actual_id)
                    || menu.mods_download_in_progress.contains_key(&mod_id)
                {
                    return Task::none();
                }

                menu.mods_download_in_progress
                    .insert(actual_id.clone(), (hit.title.clone(), ModOperation::Deleting));

                let id_for_msg = actual_id.clone();
                return Task::perform(
                    store::delete_mods(vec![actual_id], selected_instance),
                    move |n| {
                        InstallModsMessage::UninstallComplete((id_for_msg.clone(), n.strerr()))
                            .into()
                    },
                );
            }
            InstallModsMessage::UninstallComplete((req_id, Ok(ids))) => {
                if let State::ModsDownload(menu) = &mut self.state {
                    menu.mods_download_in_progress.remove(&req_id);
                    menu.recently_installed.remove(&req_id);
                    for id in ids {
                        menu.mods_download_in_progress.remove(&id);
                        menu.recently_installed.remove(&id);
                        menu.mod_index.mods.remove(&id);
                    }
                }
            }
        }
        Task::none()
    }

    async fn open_mods_store(&mut self) -> Result<Task<Message>, JsonFileError> {
        let Some(instance) = self.selected_instance.clone() else {
            return Ok(Task::none());
        };

        let config = InstanceConfigJson::read(&instance).await?;
        let version_json = if let State::EditMods(menu) = &self.state {
            menu.file_data.details.clone()
        } else {
            Box::new(VersionDetails::load(&instance).await?)
        };
        let mod_index = ModIndex::load(&instance).await?;
        let saved_layout = self
            .config
            .persistent
            .as_ref()
            .map(|p| p.mod_store_layout)
            .unwrap_or_default();

        let menu = MenuModsDownload {
            scroll_offset: AbsoluteOffset::default(),
            viewport_height: 620.0,
            config,
            version_json,
            latest_load: Instant::now(),
            query: String::new(),
            results: None,
            opened_mod: None,
            mod_descriptions: HashMap::new(),
            mods_download_in_progress: HashMap::new(),
            recently_installed: std::collections::HashSet::new(),
            info_message: None,
            pending_modpack_confirm: None,
            mod_index,
            is_loading_continuation: false,
            has_continuation_ended: false,
            description: None,
            categories: ModCategoryState::default(),
            force_open_source: false,

            backend: StoreBackendType::Curseforge,
            query_type: QueryType::Mods,
            sort: SearchSort::default(),
            layout: saved_layout,
            ui_lang: self.config.c_language().to_owned(),
            search_generation: 0,
        };
        let task = Task::batch([
            menu.search_store(instance.is_server(), 0),
            menu.load_categories(),
        ]);
        self.state = State::ModsDownload(Box::new(menu));
        Ok(task)
    }

    fn mod_download(&mut self, index: usize) -> Task<Message> {
        let Some(selected_instance) = self.selected_instance.clone() else {
            return Task::none();
        };
        let State::ModsDownload(menu) = &mut self.state else {
            return Task::none();
        };
        let Some(results) = &menu.results else {
            err!("Couldn't download mod: Search results empty");
            return Task::none();
        };
        let Some(hit) = results.mods.get(index) else {
            err!("Couldn't download mod: Not present in results");
            return Task::none();
        };

        let mod_id = ModId::from_pair(&hit.id, results.backend);
        if let Some((_, operation)) = menu.mods_download_in_progress.get(&mod_id) {
            // Already downloading/deleting this mod; don't start it
            // twice. Pressing the button again instead *cancels* a
            // running Modrinth download; deletions and CurseForge
            // downloads can't be cancelled cooperatively here.
            if matches!(mod_id, ModId::Modrinth(_))
                && matches!(operation, ModOperation::Downloading)
            {
                ModrinthBackend::request_download_cancel(&mod_id.get_internal_id());
            }
            return Task::none();
        }

        let id = mod_id.clone();

        if let QueryType::ModPacks = menu.query_type {
            // Show an inline modal confirmation overlay inside the store so
            // we NEVER destroy the store state or switch back to Mods!
            menu.pending_modpack_confirm = Some((id, hit.title.clone()));
            Task::none()
        } else {
            menu.mods_download_in_progress
                .insert(mod_id, (hit.title.clone(), ModOperation::Downloading));
            ModrinthBackend::clear_download_cancel(&id.get_internal_id());
            let id_for_msg = id.clone();
            Task::perform(
                async move { store::download_mod(&id, &selected_instance, None).await },
                move |n| {
                    InstallModsMessage::DownloadComplete((id_for_msg.clone(), n.strerr())).into()
                },
            )
        }
    }
}

impl MenuModsDownload {
    fn search_store(&self, is_server: bool, offset: usize) -> Task<Message> {
        let categories = self
            .categories
            .selected
            .iter()
            .filter_map(|slug| {
                self.categories
                    .categories
                    .as_ref()
                    .ok()
                    .and_then(|categories| categories.iter().find_map(|n| n.search_for_slug(slug)))
                    .cloned()
            })
            .collect();

        let query = Query {
            name: self.query.clone(),
            version: self.version_json.get_id().into_owned(),
            loader: self.config.mod_type,
            server_side: is_server,
            kind: self.query_type,
            open_source: self.force_open_source,
            categories,
            categories_use_all: self.categories.use_all,
            sort: self.sort,
        };
        Task::perform(store::search(query, offset, self.backend), |n| {
            InstallModsMessage::SearchResult(n.strerr()).into()
        })
    }

    fn load_categories(&self) -> Task<Message> {
        Task::perform(store::get_categories(self.query_type, self.backend), |n| {
            InstallModsMessage::CategoriesLoaded(n.strerr()).into()
        })
    }
}
