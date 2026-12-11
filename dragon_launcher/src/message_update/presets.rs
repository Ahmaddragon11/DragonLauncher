use iced::Task;
use ql_core::{IntoIoError, IntoStringError};
use ql_mod_manager::store::{QueryType, SelectedMod};
use std::collections::HashSet;

use crate::state::{
    EditPresetsMessage, InfoMessage, Launcher, MenuCurseforgeManualDownload, MenuEditPresets,
    Message, SelectedState, State,
};

macro_rules! iflet_manage_preset {
    ($self:ident, $($field:ident),+, { $($code:tt)* }) => {
        if let State::ManagePresets(MenuEditPresets {
            $($field,)* ..
        }) = &mut $self.state
        {
            $($code)*
        }
    };
}

impl Launcher {
    pub fn update_edit_presets(&mut self, message: EditPresetsMessage) -> Task<Message> {
        match message {
            EditPresetsMessage::Open => self.go_to_edit_presets_menu(),
            EditPresetsMessage::ToggleCheckbox(name, id, enable) => {
                iflet_manage_preset!(self, selected_mods, selected_state, {
                    if enable {
                        selected_mods.insert(SelectedMod::Downloaded { name, id });
                    } else {
                        selected_mods.remove(&SelectedMod::Downloaded { name, id });
                    }
                    *selected_state = SelectedState::Some;
                });
            }
            EditPresetsMessage::ToggleCheckboxLocal(local, enable) => {
                iflet_manage_preset!(self, selected_mods, selected_state, {
                    let m = SelectedMod::Local(local);
                    if enable {
                        selected_mods.insert(m);
                    } else {
                        selected_mods.remove(&m);
                    }
                    *selected_state = SelectedState::Some;
                });
            }
            EditPresetsMessage::SelectAll => {
                self.preset_select_all();
            }
            EditPresetsMessage::ToggleIncludeConfig(enable) => {
                iflet_manage_preset!(self, include_config, {
                    *include_config = enable;
                });
            }
            EditPresetsMessage::CollectionNameInput(name) => {
                iflet_manage_preset!(self, collection_name, {
                    *collection_name = name;
                });
            }
            EditPresetsMessage::SaveToCollection => {
                iflet_manage_preset!(
                    self,
                    selected_mods,
                    is_building,
                    include_config,
                    save_to_collections,
                    {
                        if *is_building || selected_mods.is_empty() {
                            return Task::none();
                        }
                        *is_building = true;
                        *save_to_collections = true;
                        let selected_instance = self.selected_instance.clone().unwrap();
                        let selected_mods = selected_mods.clone();
                        let include_config = *include_config;
                        return Task::perform(
                            ql_mod_manager::Preset::generate(
                                selected_instance,
                                selected_mods,
                                include_config,
                            ),
                            |n| EditPresetsMessage::BuildYourOwnEnd(n.strerr()).into(),
                        );
                    }
                );
            }
            EditPresetsMessage::BuildYourOwn => {
                iflet_manage_preset!(
                    self,
                    selected_mods,
                    is_building,
                    include_config,
                    save_to_collections,
                    {
                        if *is_building {
                            return Task::none();
                        }
                        *is_building = true;
                        *save_to_collections = false;
                        let selected_instance = self.selected_instance.clone().unwrap();
                        let selected_mods = selected_mods.clone();
                        let include_config = *include_config;
                        return Task::perform(
                            ql_mod_manager::Preset::generate(
                                selected_instance,
                                selected_mods,
                                include_config,
                            ),
                            |n| EditPresetsMessage::BuildYourOwnEnd(n.strerr()).into(),
                        );
                    }
                );
            }
            EditPresetsMessage::BuildYourOwnEnd(result) => {
                match result.map(|n| self.build_end(n)) {
                    Ok(task) => return task,
                    Err(err) => self.set_error(err),
                }
            }
            EditPresetsMessage::LoadComplete(result) => {
                match result.map(|not_allowed| {
                    if not_allowed.is_empty() {
                        let msg = if self.config.c_language() == "ar" {
                            "تم تثبيت مجموعة المودات بنجاح!"
                        } else {
                            "Mod collection applied successfully!"
                        };
                        self.go_to_edit_mods_menu(Some(InfoMessage::success(msg)))
                    } else {
                        self.state =
                            State::CurseforgeManualDownload(MenuCurseforgeManualDownload {
                                not_allowed,
                                delete_mods: true,
                            });
                        Task::none()
                    }
                }) {
                    Ok(n) => return n,
                    Err(err) => self.set_error(err),
                }
            }
        }
        Task::none()
    }

    fn preset_select_all(&mut self) {
        if let State::ManagePresets(MenuEditPresets {
            selected_mods,
            selected_state,
            sorted_mods_list,
            ..
        }) = &mut self.state
        {
            match selected_state {
                SelectedState::All => {
                    selected_mods.clear();
                    *selected_state = SelectedState::None;
                }
                SelectedState::Some | SelectedState::None => {
                    *selected_mods = sorted_mods_list
                        .iter()
                        .filter_map(|mod_info| {
                            mod_info
                                .is_manually_installed()
                                .then_some(mod_info.clone().into())
                        })
                        .collect();
                    *selected_state = SelectedState::All;
                }
            }
        }
    }

    pub fn go_to_edit_presets_menu(&mut self) {
        let State::EditMods(menu) = &self.state else {
            return;
        };

        // I'm anyway overhauling this thing in another PR
        let mods = || {
            menu.sorted_mods_list
                .iter()
                .filter(|n| n.project_type() == QueryType::Mods)
        };

        let selected_mods = mods()
            .filter_map(|n| n.is_manually_installed().then_some(n.clone().into()))
            .collect::<HashSet<_>>();

        let default_name = self
            .selected_instance
            .as_ref()
            .map(|i| format!("{} Pack", i.get_name()))
            .unwrap_or_else(|| "My Mod Collection".to_owned());

        let menu = MenuEditPresets {
            ui_lang: self.config.c_language().to_owned(),
            selected_mods,
            selected_state: SelectedState::All,
            is_building: false,
            include_config: true,
            collection_name: default_name,
            save_to_collections: false,
            progress: None,
            sorted_mods_list: mods().cloned().collect(),
            drag_and_drop_hovered: false,
        };

        self.state = State::ManagePresets(menu);
    }

    fn build_end(&mut self, preset: Vec<u8>) -> Task<Message> {
        let (save_to_collections, raw_name) = if let State::ManagePresets(menu) = &self.state {
            (menu.save_to_collections, menu.collection_name.clone())
        } else {
            (false, String::new())
        };

        if save_to_collections {
            let safe_name: String = raw_name
                .trim()
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let final_name = if safe_name.trim().is_empty() {
                format!("collection-{}", chrono::Local::now().format("%Y%m%d-%H%M"))
            } else {
                safe_name.trim().to_owned()
            };
            let dir = ql_core::LAUNCHER_DIR.join("collections");
            if let Err(err) = std::fs::create_dir_all(&dir).path(&dir) {
                self.set_error(err);
                return Task::none();
            }
            let path = dir.join(format!("{final_name}.qmp"));
            if let Err(err) = std::fs::write(&path, preset).path(&path) {
                self.set_error(err);
                return Task::none();
            }
            let msg = if self.config.c_language() == "ar" {
                format!("تم حفظ المجموعة «{final_name}» — يمكنك تركيبها الآن في أي نسخة!")
            } else {
                format!("Saved collection \"{final_name}\" — apply it to any instance!")
            };
            return self.go_to_edit_mods_menu(Some(InfoMessage::success(msg)));
        }

        if let Some(path) = rfd::FileDialog::new()
            .add_filter("DragonLauncher Preset", &["qmp"])
            .set_file_name("my_preset.qmp")
            .set_title("Save your DragonLauncher Preset")
            .save_file()
        {
            if let Err(err) = std::fs::write(&path, preset).path(&path) {
                self.set_error(err);
                return Task::none();
            }
            self.go_to_edit_mods_menu(Some(InfoMessage::success("Created Preset")))
        } else {
            // Save dialog cancelled: un-stick the "Building Preset" screen
            // (it has no buttons and Escape is disabled while building).
            if let State::ManagePresets(menu) = &mut self.state {
                menu.is_building = false;
            }
            Task::none()
        }
    }
}
