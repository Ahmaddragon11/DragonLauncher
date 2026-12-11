use std::sync::Arc;

use iced::{
    Alignment, Length,
    widget::{self, column, row},
};
use ql_core::{Instance, InstanceKind};

use crate::{
    config::sidebar::{FolderId, SidebarFolder, SidebarNode, SidebarNodeKind, SidebarSelection},
    icons,
    menu_renderer::{
        CTXI_SIZE, Element, FONT_MONO, ctx_button_icon, ctxbox, edition_icon_id,
        instance_icon_handle, instance_icon_id, offset, sidebar::drop_recv::drag_drop_receiver,
        tr,
    },
    state::{
        DuplicateInstanceMessage, EditInstanceMessage, LaunchMessage, LaunchModal, LaunchTab,
        Launcher, MainMenuMessage, ManageModsMessage, MenuLaunch, Message, SidebarMessage, State,
    },
    stylesheet::{
        color::Color,
        styles::{LauncherTheme, mix},
        widgets::StyleButton,
    },
};

mod drop_recv;

const LEVEL_WIDTH: u16 = 15;

#[derive(Clone, Copy)]
pub enum NodeMode {
    InTree(u16),
    Dragged,
}

impl NodeMode {
    fn get_space(self) -> widget::Space {
        widget::Space::with_width(match self {
            NodeMode::InTree(n) => LEVEL_WIDTH * n,
            NodeMode::Dragged => 0,
        })
    }

    fn get_button<'a>(
        self,
        inner: impl Into<Element<'a>>,
    ) -> widget::Button<'a, Message, LauncherTheme> {
        widget::button(row![self.get_space(), inner.into()])
            .style(|n: &LauncherTheme, status| n.style_button(status, StyleButton::FlatExtraDark))
            .padding(0)
            .width(Length::Fill)
    }
}

/// Recursively checks whether a sidebar node matches a case-insensitive search query.
pub(super) fn node_matches_search(node: &SidebarNode, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    if node.name.to_lowercase().contains(query_lower) {
        return true;
    }
    if let SidebarNodeKind::Folder(folder) = &node.kind {
        folder
            .children
            .iter()
            .any(|child| node_matches_search(child, query_lower))
    } else {
        false
    }
}

/// Counts how many instances match a search query across the sidebar tree.
pub(super) fn count_matching_instances(nodes: &[SidebarNode], query_lower: &str) -> usize {
    let mut total = 0;
    for node in nodes {
        match &node.kind {
            SidebarNodeKind::Instance(_) => {
                if query_lower.is_empty() || node.name.to_lowercase().contains(query_lower) {
                    total += 1;
                }
            }
            SidebarNodeKind::Folder(folder) => {
                total += count_matching_instances(&folder.children, query_lower);
            }
        }
    }
    total
}

impl Launcher {
    pub(super) fn get_node_rendered<'a>(
        &'a self,
        menu: &'a MenuLaunch,
        node: &'a SidebarNode,
        mode: NodeMode,
    ) -> Element<'a> {
        let search_query = if let Some(LaunchModal::SSearch(q)) = &menu.modal {
            q.trim().to_lowercase()
        } else {
            String::new()
        };

        // Tbh should be careful about careless heap allocations
        let selection = SidebarSelection::from_node(node);
        let is_selected = self.node_is_instance_selected(node);

        let show_drag_handle = !matches!(
            menu.modal,
            Some(LaunchModal::SDragging { .. } | LaunchModal::SRenamingFolder(_, _, _))
        );

        let button: Element = match &node.kind {
            SidebarNodeKind::Instance(kind) => {
                self.get_node_instance(node, &selection, mode, is_selected, *kind)
            }
            SidebarNodeKind::Folder(f) => {
                self.get_node_folder(node, &selection, mode, f, &search_query)
            }
        };

        widget::stack!(
            self.node_wrap_in_context_menu(selection.clone(), button, node.name.clone()),
            indent_guide_lines(mode, is_selected),
        )
        .push_maybe(
            show_drag_handle.then(|| row![widget::horizontal_space(), drag_handle(&selection)]),
        )
        .into()
    }

    fn get_node_folder<'a>(
        &'a self,
        node: &'a SidebarNode,
        selection: &SidebarSelection,
        mode: NodeMode,
        folder: &'a SidebarFolder,
        search_query: &str,
    ) -> Element<'a> {
        let State::Launch(menu) = &self.state else {
            return widget::Column::new().into();
        };

        let is_searching = !search_query.is_empty();
        let force_expand = folder.is_expanded || is_searching;
        let view = Self::create_folder_view(node, folder, force_expand);

        match mode {
            NodeMode::InTree(nesting) => {
                let view = view.push_maybe(drag_drop_receiver(menu, selection, node));

                let msg = SidebarMessage::ToggleFolderVisibility(folder.id).into();
                let inner: Element = if let Some(LaunchModal::SRenamingFolder(
                    id,
                    name,
                    is_creating,
                )) = &menu.modal
                {
                    if folder.id == *id {
                        renaming_folder(*id, name, *is_creating, self.config.c_language()).into()
                    } else {
                        mode.get_button(view).on_press(msg).into()
                    }
                } else {
                    mode.get_button(view).on_press(msg).into()
                };

                column![inner]
                    .push_maybe(force_expand.then(|| {
                        widget::column(
                            folder
                                .children
                                .iter()
                                .filter(|child| {
                                    !is_searching
                                        || node.name.to_lowercase().contains(search_query)
                                        || node_matches_search(child, search_query)
                                })
                                .map(|child| {
                                    self.get_node_rendered(menu, child, NodeMode::InTree(nesting + 1))
                                }),
                        )
                        .spacing(3)
                    }))
                    .spacing(3)
                    .into()
            }
            NodeMode::Dragged => drag_tooltip(row![mode.get_space(), view]).into(),
        }
    }

    fn get_node_instance<'a>(
        &'a self,
        node: &'a SidebarNode,
        selection: &SidebarSelection,
        mode: NodeMode,
        is_selected: bool,
        kind: InstanceKind,
    ) -> Element<'a> {
        let State::Launch(menu) = &self.state else {
            return widget::Column::new().into();
        };

        let text = widget::text(&*node.name)
            .size(14)
            .style(move |t: &LauncherTheme| {
                t.style_text(if is_selected {
                    Color::White
                } else {
                    Color::Light
                })
            })
            .shaping(widget::text::Shaping::Advanced);

        let instance = Instance::new(&node.name, kind);
        let icon_inner: Element = instance_icon_id(&instance)
            .and_then(|id| instance_icon_handle(&id))
            .or_else(|| instance_icon_handle(edition_icon_id(kind)))
            .map(|handle| widget::image(handle).width(24).into())
            .unwrap_or_else(|| {
                icons::file_jar_s(22)
                    .style(|t: &LauncherTheme| t.style_text(Color::SecondLight))
                    .into()
            });
        let icon_tile: Element = widget::container(icon_inner)
            .width(34)
            .height(34)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |t: &LauncherTheme| widget::container::Style {
                background: Some(iced::Background::Color(if is_selected {
                    t.accent_primary().scale_alpha(0.16)
                } else {
                    t.get(Color::Dark).scale_alpha(0.85)
                })),
                border: iced::Border {
                    color: if is_selected {
                        t.accent_primary().scale_alpha(0.55)
                    } else {
                        t.get(Color::SecondDark).scale_alpha(0.6)
                    },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            })
            .into();

        let is_copied = self
            .instance_clipboard
            .as_ref()
            .is_some_and(|c| c == &instance);
        let lang = self.config.c_language();
        let row_content = row![icon_tile, text]
            .spacing(10)
            .push_maybe(is_copied.then(|| {
                widget::container(
                    widget::text(tr(lang, "Copied", "منسوخ"))
                        .size(9)
                        .shaping(widget::text::Shaping::Advanced),
                )
                .padding([1, 5])
                .style(LauncherTheme::style_badge)
            }))
            .push_maybe(self.get_running_icon(&node.name, kind))
            .padding([6, 10])
            .width(Length::Fill)
            .align_y(Alignment::Center);

        let view = widget::stack!(row_content);

        match mode {
            NodeMode::InTree(_) => {
                let instance_target = Instance::new(&node.name, kind);
                widget::container(
                    widget::button(row![
                        mode.get_space(),
                        view.push_maybe(drag_drop_receiver(menu, selection, node))
                    ])
                    .padding(0)
                    .width(Length::Fill)
                    .style(move |t: &LauncherTheme, status| {
                        if is_selected {
                            t.style_button_pill(status, true)
                        } else {
                            match status {
                                widget::button::Status::Hovered => t.style_button_glass(status),
                                widget::button::Status::Pressed => {
                                    t.style_button_pill(status, true)
                                }
                                _ => widget::button::Style {
                                    background: Some(iced::Background::Color(
                                        iced::Color::TRANSPARENT,
                                    )),
                                    text_color: t.get(Color::Light),
                                    border: iced::Border {
                                        color: iced::Color::TRANSPARENT,
                                        width: 1.0,
                                        radius: 10.0.into(),
                                    },
                                    shadow: iced::Shadow::default(),
                                },
                            }
                        }
                    })
                    .on_press_maybe((!is_selected).then(|| {
                        MainMenuMessage::InstanceSelected(instance_target).into()
                    })),
                )
                .padding([0, 6])
                .width(Length::Fill)
                .into()
            }
            NodeMode::Dragged => drag_tooltip(row![mode.get_space(), view]).into(),
        }
    }

    fn node_is_instance_selected(&self, node: &SidebarNode) -> bool {
        self.selected_instance
            .as_ref()
            .is_some_and(|sel| node == sel)
    }

    fn node_wrap_in_context_menu<'a>(
        &self,
        selection: SidebarSelection,
        elem: impl Into<Element<'a>>,
        name: Arc<str>,
    ) -> widget::MouseArea<'a, Message, LauncherTheme> {
        widget::mouse_area(elem).on_right_press(
            MainMenuMessage::Modal(Some(LaunchModal::SCtxMenu(
                Some((selection, name)),
                self.window_state.mouse_pos,
            )))
            .into(),
        )
    }

    pub(super) fn sidebar_drag_tooltip<'a>(
        &'a self,
        menu: &'a MenuLaunch,
    ) -> Option<widget::Row<'a, Message, LauncherTheme>> {
        if let Some(LaunchModal::SDragging { being_dragged, .. }) = &menu.modal {
            if let Some(node) = self
                .config
                .sidebar
                .as_ref()
                .and_then(|n| n.get_node(being_dragged))
            {
                let node = self.get_node_rendered(menu, node, NodeMode::Dragged);
                let (x, y) = self.window_state.mouse_pos;
                let (winwidth, winheight) = self.window_state.size;
                Some(offset(
                    node,
                    (x - 160.0).clamp(0.0, (winwidth - 180.0).max(0.0)),
                    (y - 16.0).clamp(0.0, (winheight - 48.0).max(0.0)),
                ))
            } else {
                None
            }
        } else {
            None
        }
    }

    pub(super) fn sidebar_context_menu<'a>(
        menu: &'a MenuLaunch,
        lang: &str,
        window_size: (f32, f32),
        clipboard: Option<&Instance>,
        has_folders: bool,
        any_expanded: bool,
    ) -> Option<widget::Row<'a, Message, LauncherTheme>> {
        let Some(LaunchModal::SCtxMenu(instance, (raw_x, raw_y))) = &menu.modal else {
            return None;
        };

        let instance = instance.as_ref();
        let has_clipboard = clipboard.is_some();

        let new_folder_b =
            ctx_button_icon(icons::new_s(CTXI_SIZE), tr(lang, "New Folder", "مجلد جديد"))
                .on_press_with(move || {
                    SidebarMessage::NewFolder(instance.map(|n| n.0.clone())).into()
                });

        let Some((inst, name)) = instance else {
            // Right clicked in empty space
            let mut empty_items = column![new_folder_b].spacing(2);
            if has_clipboard {
                empty_items = empty_items.push(
                    ctx_button_icon(
                        icons::floppydisk_s(CTXI_SIZE),
                        tr(lang, "Paste Instance", "لصق النسخة"),
                    )
                    .on_press(SidebarMessage::PasteInstance(None).into()),
                );
            }
            if has_folders {
                let target_expanded = !any_expanded;
                empty_items = empty_items.push(
                    ctx_button_icon(
                        if target_expanded {
                            icons::arrow_down_s(CTXI_SIZE)
                        } else {
                            icons::arrow_up_s(CTXI_SIZE)
                        },
                        if target_expanded {
                            tr(lang, "Expand All Folders", "فتح كل المجلدات")
                        } else {
                            tr(lang, "Collapse All Folders", "طي كل المجلدات")
                        },
                    )
                    .on_press(SidebarMessage::SetAllExpanded(target_expanded).into()),
                );
            }
            let x = raw_x.clamp(8.0, (window_size.0 - 186.0).max(8.0));
            let y = raw_y.clamp(8.0, (window_size.1 - 120.0).max(8.0));
            return Some(offset(ctxbox(empty_items).width(176), x, y));
        };

        let menu_height = match inst {
            SidebarSelection::Instance(_, _) => 320.0,
            SidebarSelection::Folder(_) => 210.0,
        };
        let x = raw_x.clamp(8.0, (window_size.0 - 208.0).max(8.0));
        let y = raw_y.clamp(8.0, (window_size.1 - menu_height).max(8.0));

        let mut items = column![].spacing(2);
        if let SidebarSelection::Instance(inst_name, kind) = inst {
            let target = Instance::new(inst_name, *kind);
            let target_mods = target.clone();
            let target_dup = target.clone();
            let target_copy = target.clone();
            let target_folder = target.get_dot_minecraft_path();
            items = items
                .push(
                    ctx_button_icon(icons::play_s(CTXI_SIZE), tr(lang, "Play", "تشغيل")).on_press(
                        Message::Multiple(vec![
                            MainMenuMessage::InstanceSelected(target).into(),
                            LaunchMessage::Start.into(),
                            MainMenuMessage::Modal(None).into(),
                        ]),
                    ),
                )
                .push(
                    ctx_button_icon(icons::download_s(CTXI_SIZE), tr(lang, "Mods", "المودات"))
                        .on_press(Message::Multiple(vec![
                            MainMenuMessage::InstanceSelected(target_mods).into(),
                            ManageModsMessage::Open.into(),
                            MainMenuMessage::Modal(None).into(),
                        ])),
                )
                .push(
                    ctx_button_icon(
                        icons::folder_s(CTXI_SIZE),
                        tr(lang, "Open Folder", "فتح المجلد"),
                    )
                    .on_press(Message::Multiple(vec![
                        Message::CoreOpenPath(target_folder),
                        MainMenuMessage::Modal(None).into(),
                    ])),
                )
                .push(widget::Space::with_height(4))
                .push(widget::horizontal_rule(1))
                .push(widget::Space::with_height(4))
                .push(
                    ctx_button_icon(
                        icons::file_gear_s(CTXI_SIZE),
                        tr(lang, "Duplicate / Options...", "نسخ مع تخصيص..."),
                    )
                    .on_press(Message::Multiple(vec![
                        MainMenuMessage::Modal(None).into(),
                        DuplicateInstanceMessage::Open {
                            source: target_dup,
                            target_folder: None,
                        }
                        .into(),
                    ])),
                )
                .push(
                    ctx_button_icon(icons::floppydisk_s(CTXI_SIZE), tr(lang, "Copy", "نسخ"))
                        .on_press(SidebarMessage::CopyInstance(target_copy).into()),
                )
                .push_maybe(has_clipboard.then(|| {
                    ctx_button_icon(icons::new_s(CTXI_SIZE), tr(lang, "Paste", "لصق"))
                        .on_press(SidebarMessage::PasteInstance(None).into())
                }))
                .push(widget::Space::with_height(4))
                .push(widget::horizontal_rule(1))
                .push(widget::Space::with_height(4));
        } else if let SidebarSelection::Folder(folder_id) = inst {
            let fid = *folder_id;
            items = items
                .push(
                    ctx_button_icon(
                        icons::folder_s(CTXI_SIZE),
                        tr(lang, "New Subfolder", "مجلد فرعي جديد"),
                    )
                    .on_press(SidebarMessage::NewSubfolder(fid).into()),
                )
                .push_maybe(has_clipboard.then(|| {
                    ctx_button_icon(
                        icons::floppydisk_s(CTXI_SIZE),
                        tr(lang, "Paste Instance Here", "لصق النسخة هنا"),
                    )
                    .on_press(SidebarMessage::PasteInstance(Some(fid)).into())
                }))
                .push(widget::Space::with_height(4))
                .push(widget::horizontal_rule(1))
                .push(widget::Space::with_height(4));
        }

        items = items.push(new_folder_b).push(
            ctx_button_icon(icons::edit_s(CTXI_SIZE), tr(lang, "Rename", "إعادة تسمية"))
                .on_press_with(move || match inst {
                    SidebarSelection::Instance(name, kind) => Message::Multiple(vec![
                        MainMenuMessage::InstanceSelected(Instance::new(name, *kind)).into(),
                        MainMenuMessage::ChangeTab(LaunchTab::Edit).into(),
                        EditInstanceMessage::RenameToggle.into(),
                    ]),
                    SidebarSelection::Folder(folder_id) => {
                        MainMenuMessage::Modal(Some(LaunchModal::SRenamingFolder(
                            *folder_id,
                            name.to_string(),
                            false,
                        )))
                        .into()
                    }
                }),
        );

        if let SidebarSelection::Instance(inst_name, kind) = inst {
            let target = Instance::new(inst_name, *kind);
            items = items
                .push(widget::Space::with_height(4))
                .push(widget::horizontal_rule(1))
                .push(widget::Space::with_height(4))
                .push(
                    ctx_button_icon(icons::bin_s(CTXI_SIZE), tr(lang, "Delete", "حذف")).on_press(
                        Message::Multiple(vec![
                            MainMenuMessage::InstanceSelected(target).into(),
                            Message::DeleteInstanceMenu,
                            MainMenuMessage::Modal(None).into(),
                        ]),
                    ),
                );
        } else if let SidebarSelection::Folder(id) = inst {
            items = items
                .push(widget::Space::with_height(4))
                .push(widget::horizontal_rule(1))
                .push(widget::Space::with_height(4))
                .push(
                    ctx_button_icon(
                        icons::bin_s(CTXI_SIZE),
                        tr(lang, "Delete Folder", "حذف المجلد"),
                    )
                    .on_press_with(|| SidebarMessage::DeleteFolder(*id).into()),
                );
        }

        Some(offset(ctxbox(items).width(198), x, y))
    }

    fn create_folder_view<'a>(
        node: &'a SidebarNode,
        folder: &SidebarFolder,
        is_expanded: bool,
    ) -> widget::Stack<'a, Message, LauncherTheme> {
        let count = count_matching_instances(&folder.children, "");
        let name_color = if is_expanded {
            Color::White
        } else {
            Color::Light
        };
        let text = widget::text(&*node.name)
            .size(13)
            .style(move |t: &LauncherTheme| t.style_text(name_color))
            .width(Length::Fill)
            .shaping(widget::text::Shaping::Advanced);

        let chevron: Element = widget::container(
            if is_expanded {
                icons::arrow_down_s(9)
            } else {
                icons::play_s(8)
            }
            .style(move |t: &LauncherTheme| widget::text::Style {
                color: Some(if is_expanded {
                    t.accent_primary()
                } else {
                    t.get(Color::SecondLight)
                }),
            }),
        )
        .width(18)
        .height(18)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |t: &LauncherTheme| widget::container::Style {
            background: Some(iced::Background::Color(if is_expanded {
                t.accent_primary().scale_alpha(0.16)
            } else {
                t.get(Color::Dark)
            })),
            border: iced::Border {
                color: if is_expanded {
                    t.accent_primary().scale_alpha(0.35)
                } else {
                    t.get(Color::SecondDark).scale_alpha(0.75)
                },
                width: 1.0,
                radius: 5.0.into(),
            },
            ..Default::default()
        })
        .into();

        let count_pill = widget::container(
            widget::text(count.to_string())
                .font(FONT_MONO)
                .size(10)
                .style(|t: &LauncherTheme| t.style_text(Color::SecondLight)),
        )
        .padding([1, 6])
        .style(LauncherTheme::style_card_inner);

        widget::stack!(
            widget::container(
                row![
                    chevron,
                    icons::folder_s(13).style(move |t: &LauncherTheme| {
                        if is_expanded {
                            widget::text::Style {
                                color: Some(t.accent_primary()),
                            }
                        } else {
                            t.style_text(Color::SecondLight)
                        }
                    }),
                    text,
                    count_pill,
                    widget::Space::with_width(14),
                ]
                .width(Length::Fill)
                .align_y(Alignment::Center)
                .spacing(7)
                .padding([6, 8]),
            )
            .width(Length::Fill)
            .style(move |t: &LauncherTheme| widget::container::Style {
                background: Some(iced::Background::Color(if is_expanded {
                    t.get(Color::Dark).scale_alpha(0.55)
                } else {
                    iced::Color::TRANSPARENT
                })),
                border: iced::Border {
                    color: if is_expanded {
                        t.get(Color::SecondDark).scale_alpha(0.6)
                    } else {
                        iced::Color::TRANSPARENT
                    },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            })
        )
    }
}

fn renaming_folder<'a>(
    id: FolderId,
    name: &'a str,
    is_creating: bool,
    lang: &str,
) -> widget::Row<'a, Message, LauncherTheme> {
    let text_input = widget::text_input(tr(lang, "Enter name...", "أدخل الاسم..."), name)
        .id("MenuLaunch:rename_folder")
        .on_input(move |s| {
            MainMenuMessage::Modal(Some(LaunchModal::SRenamingFolder(id, s, is_creating))).into()
        })
        .on_submit(SidebarMessage::FolderRenameConfirm.into())
        .size(13)
        .padding([4, 6]);

    let done_button = widget::button(icons::checkmark_s(12))
        .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
        .padding([4, 9])
        .on_press(SidebarMessage::FolderRenameConfirm.into());

    row![text_input, done_button]
        .push_maybe((!is_creating).then(|| {
            widget::button(icons::close_s(12))
                .style(|t: &LauncherTheme, s| t.style_button(s, StyleButton::RoundDark))
                .padding([4, 9])
                .on_press(MainMenuMessage::Modal(None).into())
        }))
        .align_y(Alignment::Center)
        .padding([6, 8])
        .spacing(6)
}

/// The `| | |` lines in indentation. Eg:
///
/// ```txt
/// SomeFolder/
/// |- Instance
/// |- Folder/
/// |  |- Instance
/// |  |- Instance
/// ```
fn indent_guide_lines(
    nesting: NodeMode,
    is_selected: bool,
) -> widget::Row<'static, Message, LauncherTheme> {
    match nesting {
        NodeMode::InTree(nesting) => widget::row((0..nesting).map(|_| {
            row![
                widget::Space::with_width(LEVEL_WIDTH - 2),
                widget::vertical_rule(1).style(move |t: &LauncherTheme| t.style_rule(
                    if is_selected {
                        Color::Mid
                    } else {
                        Color::SecondDark
                    },
                    1
                ))
            ]
            .into()
        })),
        NodeMode::Dragged => widget::Row::new(),
    }
}

fn drag_tooltip<'a>(
    node_view: impl Into<Element<'a>>,
) -> widget::Container<'a, Message, LauncherTheme> {
    widget::container(node_view)
        .style(|t: &LauncherTheme| {
            t.style_container_bg_semiround([true; 4], Some((Color::ExtraDark, 0.9)))
        })
        .width(200)
}

fn drag_handle(selection: &SidebarSelection) -> widget::MouseArea<'static, Message, LauncherTheme> {
    widget::mouse_area(
        row![
            widget::text(":")
                .size(16)
                .style(|t: &LauncherTheme| widget::text::Style {
                    // color: Some(mix(t.get(Color::Mid), t.get(Color::Dark))),
                    color: Some(mix(t.get(Color::Mid), t.get(Color::SecondDark))),
                    // color: Some(t.get(Color::Mid)),
                })
        ]
        .padding([4, 12]),
    )
    .on_press(
        MainMenuMessage::Modal(Some(LaunchModal::SDragging {
            being_dragged: selection.clone(),
            dragged_to: None,
        }))
        .into(),
    )
}
