//! Environment-variable state: an ordered list of named containers, each a set
//! of unique `KEY=value` pairs, plus the selection and the list/table filters.
//!
//! Containers form one flat namespace: a placeholder is written
//! `{{CONTAINER.KEY}}`, so lookups are fully qualified and there is no notion of
//! an "active" environment. Names and keys are always uppercase with no spaces —
//! [`sanitize_name`] enforces that on input, so stored data is already valid.
//!
//! Mirrors the mock-server model ([`ServerState`](super::server::ServerState) /
//! [`ServerList`](super::server::list::ServerList) /
//! [`ServerEntity`](super::server::entity::ServerEntity)): a slotmap for stable
//! selection keys, a parallel `order` vector for display order, and each item's
//! data wrapped in an [`EditableEntity`] with an `is_changed` flag so it joins
//! the app-wide draft/save/dirty flow.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use slotmap::{DefaultKey, SlotMap};

use crate::state::client::EditableEntity;

/// Stable key of an [`EnvContainer`] within an [`EnvState`].
pub type EnvId = DefaultKey;

/// Force `raw` into the container/key shape: uppercase, no spaces.
///
/// Applied on every name/key keystroke so fields can never hold an invalid
/// value (the chosen input model — auto-transform rather than validate).
pub fn sanitize_name(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_uppercase)
        .collect()
}

/// Persisted data of one container: a name and its key/value pairs.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct EnvContainerData {
    /// Display name and the `CONTAINER` half of every `{{CONTAINER.KEY}}`
    /// referencing this container. Uppercase, no spaces.
    pub name: String,
    /// Key/value pairs. Keys are unique within a container and uppercase.
    pub vars: Vec<(String, String)>,
    /// Scratch buffer for the "new variable" row; not persisted.
    #[serde(skip)]
    pub new_var: (String, String),
}

impl Default for EnvContainerData {
    fn default() -> Self {
        Self {
            name: "NEW".into(),
            vars: Vec::new(),
            new_var: (String::new(), String::new()),
        }
    }
}

impl EnvContainerData {
    /// Whether `key` is already used (case-sensitive, since keys are stored
    /// uppercase). Used to reject duplicate keys within a container.
    pub fn has_key(&self, key: &str) -> bool {
        self.vars.iter().any(|(k, _)| k == key)
    }
}

/// A single container: its editable data plus the unsaved-changes flag.
///
/// Same surface as [`ServerEntity`](super::server::entity::ServerEntity): a new
/// container starts `is_changed: true` (there is nothing on disk for it yet),
/// while a loaded one starts `false`.
#[derive(Clone, Debug)]
pub struct EnvContainer {
    data: EditableEntity<EnvContainerData>,
    is_changed: bool,
}

impl EnvContainer {
    /// Wrap `data` as an unmodified container (used when loading from disk).
    pub fn new(data: EnvContainerData) -> Self {
        Self {
            data: EditableEntity::new(data),
            is_changed: false,
        }
    }

    /// Currently displayed data (draft while editing, else committed original).
    pub fn data(&self) -> &EnvContainerData {
        self.data.current()
    }

    /// The underlying editable, for reaching the saved `original` to persist.
    pub fn editable(&self) -> &EditableEntity<EnvContainerData> {
        &self.data
    }

    /// The underlying editable, for mutating the draft.
    pub fn editable_mut(&mut self) -> &mut EditableEntity<EnvContainerData> {
        &mut self.data
    }

    /// Start editing: clone the saved data into a draft if there isn't one.
    pub fn begin_edit(&mut self) {
        self.data.begin_edit();
    }

    /// Promote the draft to saved data. Does not clear the changed flag.
    pub fn commit(&mut self) {
        self.data.commit();
    }

    /// Discard the draft, reverting to the saved data.
    pub fn cancel(&mut self) {
        self.data.cancel();
    }

    /// Whether this container has unsaved changes.
    pub fn is_changed(&self) -> bool {
        self.is_changed
    }

    /// Mark as having unsaved changes.
    pub fn as_changed(&mut self) {
        self.is_changed = true;
    }

    /// Mark as saved.
    pub fn as_unchanged(&mut self) {
        self.is_changed = false;
    }
}

/// The Environment page's state: the containers, what's selected, and the
/// list/table search filters (which are UI-only and never persisted).
#[derive(Clone, Debug, Default)]
pub struct EnvState {
    containers: SlotMap<EnvId, EnvContainer>,
    order: Vec<EnvId>,
    /// Currently open container, or `None`.
    selected: Option<EnvId>,
    /// Needle for the left-hand container list (matched against the name).
    filter: String,
    /// Needle for the selected container's key/value table.
    var_filter: String,
    /// Whether the table search ignores case (bound to the toggle button).
    var_filter_ignore_case: bool,
}

impl EnvState {
    /// Create empty state: no containers, nothing selected.
    pub fn new() -> Self {
        Self::default()
    }

    /// Build state from persisted container data. Loaded containers start
    /// unchanged.
    pub fn from_persisted(containers: Vec<EnvContainerData>) -> Self {
        let mut state = Self::new();
        for data in containers {
            state.add(EnvContainer::new(data));
        }
        state
    }

    /// Committed (original) data for every container, in display order, ready to
    /// persist.
    pub fn export(&self) -> Vec<EnvContainerData> {
        self.iter()
            .map(|(_, container)| container.editable().original().clone())
            .collect()
    }

    /// Append a container to the end of the list.
    ///
    /// # Returns
    /// Its new id.
    pub fn add(&mut self, container: EnvContainer) -> EnvId {
        let id = self.containers.insert(container);
        self.order.push(id);
        id
    }

    /// Insert `container` right after `anchor` in the display order (appended
    /// when the anchor is gone), select it, and return its id.
    pub fn insert_after(&mut self, container: EnvContainer, anchor: EnvId) -> EnvId {
        let id = self.containers.insert(container);
        let pos = self
            .order
            .iter()
            .position(|existing| *existing == anchor)
            .map(|i| i + 1)
            .unwrap_or(self.order.len());
        self.order.insert(pos, id);
        self.select(id);
        id
    }

    /// Add a new, empty container, mark it changed, select it, and return its id.
    ///
    /// Container names must be unique (they are the `CONTAINER` half of every
    /// `{{CONTAINER.KEY}}` reference), so a fresh one gets the first free
    /// `NEW`, `NEW2`, `NEW3`, … name.
    pub fn add_container(&mut self) -> EnvId {
        let name = self.unique_name("NEW");
        let mut container = EnvContainer::new(EnvContainerData {
            name,
            ..EnvContainerData::default()
        });
        container.as_changed();
        let id = self.add(container);
        self.select(id);
        id
    }

    /// The first of `base`, `base2`, `base3`, … not already used by a container.
    fn unique_name(&self, base: &str) -> String {
        let taken = |name: &str| self.iter().any(|(_, c)| c.data().name == name);
        if !taken(base) {
            return base.to_string();
        }
        (2..)
            .map(|n| format!("{base}{n}"))
            .find(|candidate| !taken(candidate))
            .expect("an unused suffix always exists")
    }

    /// Remove a container and drop it from the display order. Clears the
    /// selection if it pointed at this container. No-op for a stale id.
    pub fn remove(&mut self, id: EnvId) {
        self.containers.remove(id);
        self.order.retain(|existing| *existing != id);
        if self.selected == Some(id) {
            self.selected = None;
        }
    }

    /// Look up a container. `None` if the id is stale.
    pub fn get(&self, id: EnvId) -> Option<&EnvContainer> {
        self.containers.get(id)
    }

    /// Look up a container for mutation. `None` if the id is stale.
    pub fn get_mut(&mut self, id: EnvId) -> Option<&mut EnvContainer> {
        self.containers.get_mut(id)
    }

    /// Containers in display order, paired with their id.
    pub fn iter(&self) -> impl Iterator<Item = (EnvId, &EnvContainer)> {
        self.order
            .iter()
            .filter_map(|id| self.containers.get(*id).map(|container| (*id, container)))
    }

    /// The open container's id, if any.
    pub fn selected(&self) -> Option<EnvId> {
        self.selected
    }

    /// Open the container `id`.
    pub fn select(&mut self, id: EnvId) {
        self.selected = Some(id);
    }

    /// The open container.
    ///
    /// # Returns
    /// `None` when nothing is selected or the id is stale (e.g. just deleted).
    pub fn get_selected(&self) -> Option<&EnvContainer> {
        self.containers.get(self.selected?)
    }

    /// The open container, for mutation. `None` when nothing is selected or the
    /// id is stale.
    pub fn get_selected_mut(&mut self) -> Option<&mut EnvContainer> {
        self.containers.get_mut(self.selected?)
    }

    /// The left-list search needle.
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// The left-list search needle, for mutation (bound to the search box).
    pub fn filter_mut(&mut self) -> &mut String {
        &mut self.filter
    }

    /// The key/value table search needle.
    pub fn var_filter(&self) -> &str {
        &self.var_filter
    }

    /// The key/value table search needle, for mutation (bound to the search box).
    pub fn var_filter_mut(&mut self) -> &mut String {
        &mut self.var_filter
    }

    /// Whether the table search ignores case.
    pub fn var_filter_ignore_case(&self) -> bool {
        self.var_filter_ignore_case
    }

    /// Flip the table search's ignore-case mode (the toggle button).
    pub fn toggle_var_filter_ignore_case(&mut self) {
        self.var_filter_ignore_case = !self.var_filter_ignore_case;
    }

    /// Whether any container has unsaved changes.
    pub fn any_changed(&self) -> bool {
        self.containers.values().any(|c| c.is_changed())
    }

    /// Commit every container's draft into its original and clear its changed
    /// flag.
    pub fn commit_all(&mut self) {
        for container in self.containers.values_mut() {
            container.commit();
            container.as_unchanged();
        }
    }

    /// Flat `"CONTAINER.KEY" -> value` map over all containers, built from the
    /// **current** (draft-or-saved) values so substitution uses what the user
    /// sees. A later duplicate `CONTAINER.KEY` overwrites an earlier one.
    pub fn lookup_map(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for (_, container) in self.iter() {
            let data = container.data();
            for (key, value) in &data.vars {
                map.insert(format!("{}.{}", data.name, key), value.clone());
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_uppercases_and_strips_spaces() {
        assert_eq!(sanitize_name("my key"), "MYKEY");
        assert_eq!(sanitize_name("Api_Host"), "API_HOST");
        assert_eq!(sanitize_name("  a b\tc "), "ABC");
    }

    #[test]
    fn lookup_map_qualifies_keys_by_container() {
        let mut state = EnvState::new();
        let mut data = EnvContainerData {
            name: "API".into(),
            ..Default::default()
        };
        data.vars.push(("HOST".into(), "example.com".into()));
        data.vars.push(("PORT".into(), "443".into()));
        state.add(EnvContainer::new(data));

        let map = state.lookup_map();
        assert_eq!(map.get("API.HOST").map(String::as_str), Some("example.com"));
        assert_eq!(map.get("API.PORT").map(String::as_str), Some("443"));
        assert_eq!(map.get("API.MISSING"), None);
    }

    #[test]
    fn added_containers_get_unique_names() {
        let mut state = EnvState::new();
        let a = state.add_container();
        let b = state.add_container();
        let c = state.add_container();
        assert_eq!(state.get(a).unwrap().data().name, "NEW");
        assert_eq!(state.get(b).unwrap().data().name, "NEW2");
        assert_eq!(state.get(c).unwrap().data().name, "NEW3");
    }

    #[test]
    fn has_key_detects_duplicates() {
        let mut data = EnvContainerData::default();
        data.vars.push(("TOKEN".into(), "x".into()));
        assert!(data.has_key("TOKEN"));
        assert!(!data.has_key("OTHER"));
    }

    #[test]
    fn remove_clears_dangling_selection() {
        let mut state = EnvState::new();
        let id = state.add_container();
        assert_eq!(state.selected(), Some(id));
        state.remove(id);
        assert_eq!(state.selected(), None);
        assert!(state.get(id).is_none());
    }
}
