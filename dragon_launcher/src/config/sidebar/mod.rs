use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use ql_core::InstanceKind;
use serde::{Deserialize, Serialize};

mod drag_drop;
mod types;

pub use types::*;

// Since: v0.5.1
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SidebarConfig {
    pub list: Vec<SidebarNode>,
    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

impl SidebarConfig {
    pub fn contains_instance(&self, name: &str, instance_kind: InstanceKind) -> bool {
        for node in &self.list {
            if node.contains_instance(name, instance_kind) {
                return true;
            }
        }
        false
    }

    pub fn retain_instances<F: FnMut(&SidebarNode) -> bool>(&mut self, mut f: F) {
        let f = &mut f;
        self.list.retain_mut(|node| node.retain_instances(f));
    }

    pub fn new_folder_at(&mut self, selection: Option<SidebarSelection>, name: &str) -> FolderId {
        fn walk(
            node: &mut SidebarNode,
            selection: &SidebarSelection,
            name: &str,
        ) -> Option<FolderId> {
            let SidebarNodeKind::Folder(f) = &mut node.kind else {
                return None;
            };
            let mut index = None;
            for (i, child) in f.children.iter_mut().enumerate() {
                if child == selection {
                    index = Some(i + 1);
                    break;
                }
                if let Some(f) = walk(child, selection, name) {
                    return Some(f);
                }
            }

            let index = index?;
            let folder = SidebarNode::new_folder(Arc::from(name));
            let id = folder
                .get_folder_id()
                .expect("should be folder, not instance");
            f.children.insert(index, folder);
            Some(id)
        }

        if let Some(selection) = selection {
            for (i, child) in self.list.iter_mut().enumerate() {
                if *child == selection {
                    let folder = SidebarNode::new_folder(Arc::from(name));
                    let id = folder
                        .get_folder_id()
                        .expect("should be folder, not instance");
                    self.list.insert(i + 1, folder);
                    return id;
                }
                if let Some(f) = walk(child, &selection, name) {
                    return f;
                }
            }
        }

        let folder = SidebarNode::new_folder(Arc::from(name));
        let id = folder
            .get_folder_id()
            .expect("should be folder, not instance");
        self.list.push(folder);
        id
    }

    pub fn delete_folder(&mut self, folder_id: FolderId) {
        fn remove_in_vec(list: &mut Vec<SidebarNode>, folder_id: FolderId) -> bool {
            let mut i = 0;
            while i < list.len() {
                if let SidebarNodeKind::Folder(f) = &mut list[i].kind {
                    if f.id == folder_id {
                        let node = list.remove(i);
                        if let SidebarNodeKind::Folder(removed) = node.kind {
                            for (offset, child) in removed.children.into_iter().enumerate() {
                                list.insert(i + offset, child);
                            }
                        }
                        return true;
                    }
                    if remove_in_vec(&mut f.children, folder_id) {
                        return true;
                    }
                }
                i += 1;
            }
            false
        }

        remove_in_vec(&mut self.list, folder_id);
    }

    /// Creates a new subfolder directly inside `parent_id` and expands the parent.
    pub fn new_subfolder(&mut self, parent_id: FolderId, name: &str) -> FolderId {
        fn walk(list: &mut [SidebarNode], parent_id: FolderId, name: &str) -> Option<FolderId> {
            for node in list {
                if let SidebarNodeKind::Folder(f) = &mut node.kind {
                    if f.id == parent_id {
                        let folder = SidebarNode::new_folder(Arc::from(name));
                        let id = folder
                            .get_folder_id()
                            .expect("should be folder, not instance");
                        f.is_expanded = true;
                        f.children.push(folder);
                        return Some(id);
                    }
                    if let Some(id) = walk(&mut f.children, parent_id, name) {
                        return Some(id);
                    }
                }
            }
            None
        }

        if let Some(id) = walk(&mut self.list, parent_id, name) {
            id
        } else {
            self.new_folder_at(None, name)
        }
    }

    pub fn set_all_folders_expanded(&mut self, expanded: bool) {
        fn walk(list: &mut [SidebarNode], expanded: bool) {
            for node in list {
                if let SidebarNodeKind::Folder(f) = &mut node.kind {
                    f.is_expanded = expanded;
                    walk(&mut f.children, expanded);
                }
            }
        }
        walk(&mut self.list, expanded);
    }

    pub fn has_any_expanded_folder(&self) -> bool {
        fn walk(list: &[SidebarNode]) -> bool {
            for node in list {
                if let SidebarNodeKind::Folder(f) = &node.kind {
                    if f.is_expanded || walk(&f.children) {
                        return true;
                    }
                }
            }
            false
        }
        walk(&self.list)
    }

    pub fn has_any_folder(&self) -> bool {
        self.list
            .iter()
            .any(|n| matches!(n.kind, SidebarNodeKind::Folder(_)))
    }

    /// Lists all folders in tree order with their display path (e.g. `Modded / Fabric`).
    #[must_use]
    pub fn all_folders(&self) -> Vec<(FolderId, String)> {
        fn walk(list: &[SidebarNode], prefix: &str, out: &mut Vec<(FolderId, String)>) {
            for node in list {
                if let SidebarNodeKind::Folder(f) = &node.kind {
                    let label = if prefix.is_empty() {
                        node.name.to_string()
                    } else {
                        format!("{prefix} / {}", node.name)
                    };
                    out.push((f.id, label.clone()));
                    walk(&f.children, &label, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.list, "", &mut out);
        out
    }

    /// Inserts an instance node either inside `target_folder` (expanding it),
    /// or right after `after_instance` in whichever folder contains it, or at root.
    pub fn insert_instance_at(
        &mut self,
        name: Arc<str>,
        kind: InstanceKind,
        target_folder: Option<FolderId>,
        after_instance: Option<&ql_core::Instance>,
    ) {
        if self.contains_instance(&name, kind) {
            return;
        }
        let new_node = SidebarNode::new_instance(name, kind);

        if let Some(folder_id) = target_folder {
            fn insert_in_folder(
                list: &mut [SidebarNode],
                folder_id: FolderId,
                node: SidebarNode,
            ) -> Result<(), SidebarNode> {
                let mut pending = Some(node);
                for item in list {
                    if let SidebarNodeKind::Folder(f) = &mut item.kind {
                        if f.id == folder_id {
                            f.is_expanded = true;
                            f.children.push(pending.take().unwrap());
                            return Ok(());
                        }
                        if let Some(p) = pending.take() {
                            match insert_in_folder(&mut f.children, folder_id, p) {
                                Ok(()) => return Ok(()),
                                Err(returned) => pending = Some(returned),
                            }
                        }
                    }
                }
                Err(pending.unwrap())
            }
            if let Err(returned) = insert_in_folder(&mut self.list, folder_id, new_node) {
                self.list.push(returned);
            }
            return;
        }

        if let Some(src) = after_instance {
            fn insert_after(
                list: &mut Vec<SidebarNode>,
                src: &ql_core::Instance,
                node: SidebarNode,
            ) -> Result<(), SidebarNode> {
                if let Some(idx) = list.iter().position(|n| n == src) {
                    list.insert(idx + 1, node);
                    return Ok(());
                }
                let mut pending = Some(node);
                for item in list {
                    if let SidebarNodeKind::Folder(f) = &mut item.kind
                        && let Some(p) = pending.take()
                    {
                        match insert_after(&mut f.children, src, p) {
                            Ok(()) => return Ok(()),
                            Err(returned) => pending = Some(returned),
                        }
                    }
                }
                Err(pending.unwrap())
            }
            if let Err(returned) = insert_after(&mut self.list, src, new_node) {
                self.list.push(returned);
            }
            return;
        }

        self.list.push(new_node);
    }

    pub fn rename(&mut self, selection: &SidebarSelection, new_name: &str) {
        // An empty/whitespace name would leave an invisible, unclickable
        // node; ignore such renames instead of blanking the node.
        if new_name.trim().is_empty() {
            return;
        }

        fn walk(node: &mut SidebarNode, selection: &SidebarSelection, new_name: &str) -> bool {
            if node == selection {
                node.name = Arc::from(new_name);
                return true;
            }

            if let SidebarNodeKind::Folder(f) = &mut node.kind {
                for child in &mut f.children {
                    if walk(child, selection, new_name) {
                        return true;
                    }
                }
            }
            false
        }

        for child in &mut self.list {
            if walk(child, selection, new_name) {
                break;
            }
        }
    }

    pub fn toggle_visibility(&mut self, id: FolderId) {
        fn walk(node: &mut SidebarNode, folder_id: FolderId) {
            if let SidebarNodeKind::Folder(f) = &mut node.kind {
                if folder_id == f.id {
                    f.is_expanded = !f.is_expanded;
                } else {
                    for child in &mut f.children {
                        walk(child, folder_id);
                    }
                }
            }
        }

        for child in &mut self.list {
            walk(child, id);
        }
    }

    #[must_use]
    pub fn get_node(&self, selection: &SidebarSelection) -> Option<&SidebarNode> {
        fn walk<'a>(
            child: &'a SidebarNode,
            selection: &SidebarSelection,
        ) -> Option<&'a SidebarNode> {
            if child == selection {
                return Some(child);
            }
            if let SidebarNodeKind::Folder(f) = &child.kind {
                for child in &f.children {
                    if let Some(sel) = walk(child, selection) {
                        return Some(sel);
                    }
                }
            }
            None
        }

        for child in &self.list {
            if let Some(node) = walk(child, selection) {
                return Some(node);
            }
        }
        None
    }

    // I've tried fixing an entry duplication bug
    // (most likely caused by an incorrect `contains_instance` implementation).
    // But never can be too safe!
    pub fn fix(&mut self) {
        // The sidebar is loaded from a (possibly hand-edited) JSON file,
        // and most operations on it recurse over the folder tree. Prune
        // absurdly deep nesting here so a malformed config cannot stack
        // overflow the launcher on load.
        const MAX_DEPTH: usize = 64;

        fn visit(n: &mut SidebarNode, visited: &mut HashSet<SidebarSelection>, depth: usize) {
            if let SidebarNodeKind::Folder(f) = &mut n.kind {
                if depth >= MAX_DEPTH {
                    f.children.clear();
                    return;
                }
                f.children.retain_mut(|n| {
                    if !visited.insert(SidebarSelection::from_node(n)) {
                        return false;
                    }
                    visit(n, visited, depth + 1);
                    true
                });
            }
        }

        let mut visited = HashSet::new();
        self.list.retain_mut(|n| {
            if !visited.insert(SidebarSelection::from_node(n)) {
                return false;
            }
            visit(n, &mut visited, 1);
            true
        });
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SidebarNode {
    pub name: Arc<str>,
    // icon: Option<String>
    pub kind: SidebarNodeKind,
    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

impl SidebarNode {
    #[must_use]
    fn contains_instance(&self, name: &str, instance_kind: InstanceKind) -> bool {
        match &self.kind {
            SidebarNodeKind::Instance(kind) => {
                if *kind == instance_kind && &*self.name == name {
                    return true;
                }
            }
            SidebarNodeKind::Folder(f) => {
                for child in &f.children {
                    if child.contains_instance(name, instance_kind) {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[must_use]
    fn retain_instances<F: FnMut(&SidebarNode) -> bool>(&mut self, f: &mut F) -> bool {
        if let SidebarNodeKind::Folder(folder) = &mut self.kind {
            folder.children.retain_mut(|node| node.retain_instances(f));
        } else if !f(self) {
            return false;
        }
        true
    }

    #[must_use]
    fn new_folder(name: Arc<str>) -> Self {
        SidebarNode {
            name,
            kind: SidebarNodeKind::Folder(SidebarFolder::default()),
            _extra: HashMap::new(),
        }
    }

    #[must_use]
    pub fn new_instance(name: Arc<str>, kind: InstanceKind) -> Self {
        SidebarNode {
            name,
            kind: SidebarNodeKind::Instance(kind),
            _extra: HashMap::new(),
        }
    }

    #[must_use]
    fn get_folder_id(&self) -> Option<FolderId> {
        if let SidebarNodeKind::Folder(f) = &self.kind {
            Some(f.id)
        } else {
            None
        }
    }
}
