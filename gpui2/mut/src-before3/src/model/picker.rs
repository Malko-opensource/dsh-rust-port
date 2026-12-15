//! The Workspace picker's rules (`packages/client/ui-workspace/src/client/
//! WorkspacePicker.tsx` `WorkspacePickFlow`, and `path-suffix.ts`).
//! Toolkit-free: the view renders [`PickerView`] and reports its gestures.
//!
//! - Existing Workspaces are listed (display title, a distinguishing path
//!   suffix for same-titled ones), with the add action pinned below them.
//! - Search shows only with more than one Workspace; it matches titles
//!   fuzzily and paths as substrings.
//! - With nothing listed and the add action the only entry, opening the
//!   picker opens the directory flow directly, but only once the list has
//!   settled (`ready`); before that the menu shows its loading status.
//! - One picking interaction at a time: while the flow is open or its pick is
//!   being adopted, every entry is disabled.
use super::text_search::{SearchKeys, TextSearchIndex};
use super::workspaces::{Phase, WorkspaceSnapshot};

/// Rows visible before the list scrolls (`VISIBLE_WORKSPACE_ROWS`).
pub const VISIBLE_WORKSPACE_ROWS: usize = 6;

/// The directory name of the default Workspace
/// (`C_DEFAULT_WORKSPACE_DIRECTORY`), shown under its localized name.
pub fn display_title(title: &str, localized_default: &str) -> String {
    let units: Vec<u16> = title.encode_utf16().collect();
    let default: Vec<u16> = localized_default.encode_utf16().collect();
    String::from_utf16_lossy(ported_runtime::default_workspace::f_workspaceDisplayTitle(&units, &default))
}

/// For each Workspace whose display title another listed one shares, the
/// shortest run of trailing path segments no same-titled peer's path ends
/// with, keeping the path's own separators. Unique titles get `None`.
pub fn distinguishing_path_suffixes(rows: &[(String, String)]) -> Vec<Option<String>> {
    // Segments and separators alternate: `/a/b` → ["", "/", "a", "/", "b"].
    let parts: Vec<Vec<String>> = rows.iter().map(|(_, path)| split_keeping_separators(path)).collect();
    let suffix = |parts: &[String], count: usize| -> String {
        let take = (2 * count - 1).min(parts.len());
        parts[parts.len() - take..].concat()
    };
    rows.iter()
        .enumerate()
        .map(|(index, (title, _))| {
            let peers: Vec<usize> = (0..rows.len()).filter(|&other| other != index && &rows[other].0 == title).collect();
            if peers.is_empty() {
                return None;
            }
            let own = &parts[index];
            let mut count = 1;
            // A root path (`/`, `C:\`) ends in an empty segment; grow past it.
            while 2 * count - 1 < own.len()
                && (suffix(own, count).is_empty() || peers.iter().any(|&peer| suffix(&parts[peer], count) == suffix(own, count)))
            {
                count += 1;
            }
            Some(suffix(own, count))
        })
        .collect()
}

fn split_keeping_separators(path: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    for c in path.chars() {
        if c == '/' || c == '\\' {
            parts.push(c.to_string());
            parts.push(String::new());
        } else {
            parts.last_mut().expect("never empty").push(c);
        }
    }
    parts
}

/// The picker's inputs besides the Workspace snapshot.
#[derive(Debug, Clone, Default)]
pub struct PickerState {
    /// The popover is open (owner toggle).
    pub open: bool,
    pub query: String,
    /// Only offer the add action (hide existing Workspaces).
    pub add_only: bool,
    /// A directory flow is available (the native folder dialog here).
    pub flow_available: bool,
    /// The directory flow is open (native chooser pending).
    pub flow_open: bool,
    /// A picked directory is being adopted (Host `workspace/create`).
    pub picking_folder: bool,
    /// The active Workspace (trailing check).
    pub selected_id: Option<String>,
    /// The adoption error dialog: its message while open.
    pub error: Option<String>,
}

impl PickerState {
    pub fn flow_busy(&self) -> bool {
        self.flow_open || self.picking_folder
    }
}

/// One listed Workspace.
#[derive(Debug, Clone, PartialEq)]
pub struct PickerRow {
    pub id: String,
    pub title: String,
    pub path: String,
    pub suffix: Option<String>,
    pub disabled: bool,
    pub selected: bool,
}

/// What the picker renders.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickerView {
    pub menu_open: bool,
    pub show_search: bool,
    /// Listed Workspaces (or nothing: the add action is then the menu).
    pub rows: Vec<PickerRow>,
    /// The add action: `Some(disabled)` when offered.
    pub add: Option<bool>,
    /// The add action sits pinned below the rows (else it is the only entry).
    pub add_pinned: bool,
    pub max_visible_rows: Option<usize>,
    pub loading: bool,
    /// Searching found nothing (the "no results" line).
    pub no_results: bool,
    /// Opening the picker should open the directory flow at once.
    pub open_flow_directly: bool,
}

/// Derive the picker from the Workspace snapshot and its local state.
pub fn derive(snapshot: &WorkspaceSnapshot, state: &PickerState, default_name: &str) -> PickerView {
    let workspaces = &snapshot.items;
    let show_search = !state.add_only && workspaces.len() > 1;
    let busy = state.flow_busy();
    let add = state.flow_available.then_some(busy);
    let pin_add = !state.add_only && !workspaces.is_empty();
    let listed: Vec<PickerRow> = if pin_add {
        let titled: Vec<(String, String)> =
            workspaces.iter().map(|w| (display_title(&w.title, default_name), w.path.clone())).collect();
        let suffixes = distinguishing_path_suffixes(&titled);
        workspaces
            .iter()
            .zip(titled)
            .zip(suffixes)
            .map(|((workspace, (title, path)), suffix)| PickerRow {
                selected: state.selected_id.as_deref() == Some(workspace.workspace_id.as_str()),
                id: workspace.workspace_id.clone(),
                title,
                path,
                suffix,
                disabled: busy,
            })
            .collect()
    } else {
        Vec::new()
    };
    let query = if state.open && show_search { state.query.as_str() } else { "" };
    let rows = if state.open && show_search {
        let index = TextSearchIndex::new(
            listed.iter().map(|row| SearchKeys { fuzzy: vec![row.title.clone()], substring: vec![row.path.clone()] }),
        );
        index.search(query).into_iter().map(|at| listed[at].clone()).collect()
    } else {
        listed
    };
    let menu_is_empty = !pin_add && add.is_none();
    let list_settled = state.add_only || snapshot.phase == Phase::Ready;
    let add_is_the_only_entry = !pin_add && list_settled && add.is_some();
    let menu_open = state.open && !add_is_the_only_entry && !menu_is_empty;
    PickerView {
        menu_open,
        show_search,
        no_results: menu_open && pin_add && rows.is_empty(),
        rows,
        add,
        add_pinned: pin_add,
        max_visible_rows: pin_add.then_some(VISIBLE_WORKSPACE_ROWS),
        loading: menu_open && snapshot.phase == Phase::Pending,
        open_flow_directly: state.open && add_is_the_only_entry && !busy,
    }
}

/// What a gesture asks the owner to do.
#[derive(Debug, Clone, PartialEq)]
pub enum PickerEffect {
    None,
    /// A Workspace was picked: select it, close the popover.
    Pick(String),
    /// Close the popover and open the directory flow (native folder dialog).
    OpenFlow,
    /// Adopt this directory as a Workspace (Host `workspace/create`).
    Adopt(String),
}

impl PickerState {
    /// The owner's open/close toggle; closing clears the query.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        if !open {
            self.query.clear();
        }
    }

    /// A row or the add entry was chosen.
    pub fn select(&mut self, id: Option<&str>) -> PickerEffect {
        if self.flow_busy() {
            return PickerEffect::None;
        }
        match id {
            None => self.open_flow(),
            Some(id) => {
                self.set_open(false);
                PickerEffect::Pick(id.to_owned())
            }
        }
    }

    /// `openDirectoryFlow`: close the popover and any error, open the flow.
    pub fn open_flow(&mut self) -> PickerEffect {
        if !self.flow_available {
            return PickerEffect::None;
        }
        self.set_open(false);
        self.error = None;
        self.flow_open = true;
        PickerEffect::OpenFlow
    }

    /// The flow answered: a directory, or cancelled (`None`), or failed.
    pub fn flow_answered(&mut self, answer: Result<Option<String>, String>) -> PickerEffect {
        match answer {
            Ok(Some(path)) => {
                // The flow stays open (busy) until the Host answers.
                self.picking_folder = true;
                PickerEffect::Adopt(path)
            }
            Ok(None) => {
                self.flow_open = false;
                PickerEffect::None
            }
            Err(message) => {
                self.flow_open = false;
                self.error = Some(message);
                PickerEffect::None
            }
        }
    }

    /// The Host answered the adoption: the created Workspace's id, or why not.
    pub fn adopted(&mut self, result: Result<String, String>) -> PickerEffect {
        self.picking_folder = false;
        self.flow_open = false;
        match result {
            Ok(id) => PickerEffect::Pick(id),
            Err(message) => {
                self.error = Some(message);
                PickerEffect::None
            }
        }
    }

    pub fn close_error(&mut self) {
        self.error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::workspaces::WorkspaceView;

    fn suffixes(rows: &[(&str, &str)]) -> Vec<(usize, String)> {
        let rows: Vec<(String, String)> = rows.iter().map(|(t, p)| (t.to_string(), p.to_string())).collect();
        distinguishing_path_suffixes(&rows).into_iter().enumerate().filter_map(|(i, s)| s.map(|s| (i, s))).collect()
    }
    fn pairs(expected: &[(usize, &str)]) -> Vec<(usize, String)> {
        expected.iter().map(|(i, s)| (*i, s.to_string())).collect()
    }

    // Recorded: packages/client/ui-workspace/tests/path-suffix.client.spec.ts.
    #[test]
    fn path_suffixes_tell_same_titled_workspaces_apart() {
        assert!(suffixes(&[("a", "/x/a"), ("b", "/x/b")]).is_empty());
        assert_eq!(
            suffixes(&[
                ("workspace", "/home/me/a/workspace"),
                ("workspace", "/home/me/b/workspace"),
                ("workspace", "/srv/deep/b/workspace"),
                ("other", "/home/me/a/other"),
            ]),
            pairs(&[(0, "a/workspace"), (1, "me/b/workspace"), (2, "deep/b/workspace")])
        );
        assert_eq!(suffixes(&[("workspace", "/p/renamed"), ("workspace", "/q/workspace")]), pairs(&[(0, "renamed"), (1, "workspace")]));
        assert_eq!(
            suffixes(&[("workspace", "/workspace"), ("workspace", "/a/workspace"), ("w", "C:\\x\\w"), ("w", "C:\\y\\w")]),
            pairs(&[(0, "/workspace"), (1, "a/workspace"), (2, "x\\w"), (3, "y\\w")])
        );
        assert_eq!(
            suffixes(&[("disk", "/"), ("disk", "/srv/disk"), ("c", "C:\\"), ("c", "D:\\c")]),
            pairs(&[(0, "/"), (1, "disk"), (2, "C:\\"), (3, "c")])
        );
    }

    fn workspace(id: &str, title: &str, path: &str) -> WorkspaceView {
        WorkspaceView {
            workspace_id: id.into(),
            path: path.into(),
            title: title.into(),
            session_ids: vec![],
            created_at: String::new(),
            updated_at: String::new(),
        }
    }
    fn snapshot(items: Vec<WorkspaceView>, phase: Phase) -> WorkspaceSnapshot {
        WorkspaceSnapshot { phase, items, ..Default::default() }
    }
    fn open(flow: bool) -> PickerState {
        PickerState { open: true, flow_available: flow, ..Default::default() }
    }

    // Behaviour recorded in workspace-picker.client.spec.tsx (re-expressed
    // over the derived view instead of the DOM).
    #[test]
    fn an_empty_settled_list_opens_the_flow_directly_and_a_pending_one_waits() {
        let empty = snapshot(vec![], Phase::Ready);
        let view = derive(&empty, &open(true), "Default workspace");
        assert!(view.open_flow_directly && !view.menu_open);
        let pending = derive(&snapshot(vec![], Phase::Pending), &open(true), "Default workspace");
        assert!(!pending.open_flow_directly && pending.menu_open && pending.loading);
        // No flow and nothing listed: the gesture shows nothing.
        let nothing = derive(&empty, &open(false), "Default workspace");
        assert!(!nothing.menu_open && !nothing.open_flow_directly);
        // A busy flow holds the direct open back.
        let busy = PickerState { flow_open: true, ..open(true) };
        assert!(!derive(&empty, &busy, "Default workspace").open_flow_directly);
    }

    #[test]
    fn listed_workspaces_pin_add_below_and_search_needs_two() {
        let one = snapshot(vec![workspace("w1", "default-workspace", "/home/me/default-workspace")], Phase::Ready);
        let view = derive(&one, &open(true), "Default workspace");
        assert!(view.menu_open && !view.show_search && view.add_pinned);
        assert_eq!(view.add, Some(false));
        assert_eq!(view.rows[0].title, "Default workspace", "the default directory shows its localized name");
        assert_eq!(view.max_visible_rows, Some(VISIBLE_WORKSPACE_ROWS));
        let two = snapshot(
            vec![workspace("w1", "alpha", "/p/alpha"), workspace("w2", "beta", "/p/beta")],
            Phase::Ready,
        );
        let mut state = PickerState { query: "bet".into(), selected_id: Some("w1".into()), ..open(true) };
        let view = derive(&two, &state, "Default workspace");
        assert!(view.show_search);
        assert_eq!(view.rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["w2"]);
        state.query = "/p/al".into();
        let view = derive(&two, &state, "Default workspace");
        assert_eq!(view.rows.iter().map(|r| (r.id.as_str(), r.selected)).collect::<Vec<_>>(), [("w1", true)]);
        state.query = "zzz".into();
        assert!(derive(&two, &state, "Default workspace").no_results);
        // Closing clears the query.
        state.set_open(false);
        assert!(state.query.is_empty());
        // add-only lists nothing and never searches.
        let add_only = PickerState { add_only: true, ..open(true) };
        let view = derive(&two, &add_only, "Default workspace");
        assert!(view.rows.is_empty() && !view.show_search && view.open_flow_directly);
    }

    #[test]
    fn one_picking_interaction_at_a_time() {
        let two = snapshot(vec![workspace("w1", "a", "/a"), workspace("w2", "b", "/b")], Phase::Ready);
        let mut state = open(true);
        assert_eq!(state.select(None), PickerEffect::OpenFlow);
        assert!(!state.open && state.flow_open);
        let view = derive(&two, &PickerState { open: true, ..state.clone() }, "d");
        assert!(view.rows.iter().all(|r| r.disabled) && view.add == Some(true));
        assert_eq!(state.select(Some("w1")), PickerEffect::None, "entries are disabled while the flow is busy");
        assert_eq!(state.flow_answered(Ok(Some("/new".into()))), PickerEffect::Adopt("/new".into()));
        assert!(state.picking_folder);
        assert_eq!(state.adopted(Err("workspace/invalid-path: nope".into())), PickerEffect::None);
        assert_eq!(state.error.as_deref(), Some("workspace/invalid-path: nope"));
        // Choose again reopens the flow and clears the error.
        assert_eq!(state.open_flow(), PickerEffect::OpenFlow);
        assert!(state.error.is_none());
        assert_eq!(state.flow_answered(Ok(None)), PickerEffect::None);
        assert!(!state.flow_busy());
        state.set_open(true);
        assert_eq!(state.select(Some("w2")), PickerEffect::Pick("w2".into()));
        assert!(!state.open);
    }
}
