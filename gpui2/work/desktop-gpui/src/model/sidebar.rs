//! The Session sidebar: the live Session list and the Workspace browser tree
//! derived from it. Toolkit-free.
//!
//! [`SessionList`] mirrors the original session controller's list
//! (`packages/api/session-controller/src/client/sessions/manager.ts`): a
//! `session/list` pull, then the Host's `api-session/added|removed|status|
//! activity` events and the `session/control` projection frames (title and
//! list metadata) keep it current without re-listing.
//!
//! The tree is `packages/client/ui-workspace/src/client/tree.ts`
//! (`deriveGroups` and its ordering helpers) with the browser's default view
//! (`stores.ts`: group by Workspace, order by update time, groups folded
//! until opened, the current Session's group opened once).
//!
//! Known differences (step 3+): no per-Session UI status (pending approvals,
//! unread completion, failure marks), no running-subagent counts, no flat or
//! nested-folder modes, no search, no manual drag order (the reconcile helper
//! is ported and tested; nothing stores a manual order yet).
use serde_json::Value;
use std::collections::{HashMap, HashSet};

use super::workspaces::{WorkspaceSnapshot, WorkspaceView};

/// Group key for Sessions outside every Workspace.
pub const UNGROUPED_KEY: &str = "";

/// One Session row as the list knows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionSummary {
    pub id: String,
    /// Stored title (the `title` projection), possibly empty.
    pub title: String,
    pub blank: bool,
    pub running: bool,
    pub updated_at: f64,
    /// `subagent`, `side`, or none for an ordinary Session.
    pub origin: Option<String>,
    pub parent_id: Option<String>,
    pub cwd: Option<String>,
    /// The shell shows this Session in its main view (the original's
    /// `retainedBy.mainView`).
    pub main_view: bool,
}

/// The Session list: Host order plus summaries by id.
#[derive(Debug, Clone, Default)]
pub struct SessionList {
    pub ids: Vec<String>,
    pub by_id: HashMap<String, SessionSummary>,
    pub ready: bool,
    /// Projection values seen for Sessions (`title`, `sessionListMetadata`),
    /// kept apart so a later list pull does not lose them.
    projections: HashMap<String, Projected>,
    /// Host events applied while a `session/list` pull is in flight; they
    /// are replayed over its answer (the original's list mutation log), as
    /// the pull may have been cut before they happened.
    pulling: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
struct Projected {
    title: Option<String>,
    blank: Option<bool>,
    last_prompt_at: Option<f64>,
}

fn summary_from(item: &Value) -> Option<SessionSummary> {
    let id = item["sessionId"].as_str()?.to_owned();
    let text = |value: &Value| value.as_str().filter(|text| !text.is_empty()).map(str::to_owned);
    Some(SessionSummary {
        title: text(&item["projections"]["values"]["title"]).or_else(|| text(&item["title"])).unwrap_or_default(),
        blank: item["blank"].as_bool().unwrap_or(false),
        running: item["running"].as_bool().unwrap_or(false),
        updated_at: item["updatedAt"].as_f64().unwrap_or(0.0),
        origin: text(&item["origin"]),
        parent_id: text(&item["parentSessionId"]),
        cwd: text(&item["cwd"]),
        main_view: false,
        id,
    })
}

impl SessionList {
    /// A `session/list` pull starts: record events until it answers.
    pub fn begin_pull(&mut self) {
        self.pulling = Some(Vec::new());
    }

    /// The pull failed: stop recording.
    pub fn abandon_pull(&mut self) {
        self.pulling = None;
    }

    /// Replace the list from a `session/list` packet (`{ok, value: {items}}`),
    /// then replay the events recorded since [`SessionList::begin_pull`].
    /// A full pull may drop identities without a removal event.
    pub fn apply_list(&mut self, packet: &str) -> Result<(), String> {
        // Validate first: a malformed answer keeps the list and the replay log.
        let packet: Value = serde_json::from_str(packet).map_err(|error| error.to_string())?;
        let items = packet["value"]["items"].as_array().ok_or("session/list packet has no items")?;
        let replay = self.pulling.take().unwrap_or_default();
        let main = self.main_view().map(str::to_owned);
        self.ids.clear();
        self.by_id.clear();
        for item in items {
            if let Some(summary) = summary_from(item) {
                self.absorb_projection_block(&summary.id, &item["projections"]);
                self.insert(summary);
            }
        }
        self.ready = true;
        for frame in replay {
            let _ = self.apply_event(&frame);
        }
        if let Some(main) = main {
            self.set_main_view(Some(&main));
        }
        Ok(())
    }

    fn insert(&mut self, mut summary: SessionSummary) {
        if let Some(existing) = self.by_id.get(&summary.id) {
            summary.main_view = existing.main_view;
        } else {
            self.ids.push(summary.id.clone());
        }
        self.by_id.insert(summary.id.clone(), summary);
    }

    /// One Host event (`{"type":"emit","event":...,"args":[...]}` from the
    /// `$events` stream). Returns whether the list changed.
    pub fn apply_event(&mut self, frame: &str) -> Result<bool, String> {
        if let Some(log) = &mut self.pulling {
            log.push(frame.to_owned());
        }
        let frame: Value = serde_json::from_str(frame).map_err(|error| error.to_string())?;
        if frame["type"] != "emit" {
            return Ok(false);
        }
        let args = frame["args"].as_array().cloned().unwrap_or_default();
        let id = || args.first().and_then(Value::as_str).map(str::to_owned);
        Ok(match frame["event"].as_str() {
            Some("api-session/added") => match args.first().and_then(summary_from) {
                Some(summary) => {
                    self.absorb_projection_block(&summary.id, &args[0]["projections"]);
                    self.insert(summary);
                    true
                }
                None => false,
            },
            Some("api-session/removed") => match id() {
                Some(id) => {
                    self.ids.retain(|known| known != &id);
                    self.by_id.remove(&id).is_some()
                }
                None => false,
            },
            Some("api-session/status") => match (id(), args.get(1).and_then(Value::as_bool)) {
                (Some(id), Some(running)) => match self.by_id.get_mut(&id) {
                    Some(summary) => {
                        summary.running = running;
                        // A running Session is no longer the blank placeholder.
                        if running {
                            summary.blank = false;
                        }
                        true
                    }
                    None => false,
                },
                _ => false,
            },
            Some("api-session/activity") => match (id(), args.get(1).and_then(Value::as_f64)) {
                (Some(id), Some(time)) => match self.by_id.get_mut(&id) {
                    Some(summary) => {
                        summary.updated_at = summary.updated_at.max(time);
                        true
                    }
                    None => false,
                },
                _ => false,
            },
            _ => false,
        })
    }

    /// One `session/control` frame: the baseline of every attached Session's
    /// projections, then per-event changes. Only the list's keys are read.
    pub fn apply_control(&mut self, frame: &str) -> Result<bool, String> {
        let frame: Value = serde_json::from_str(frame).map_err(|error| error.to_string())?;
        match frame["type"].as_str() {
            Some("baseline") => {
                if let Some(blocks) = frame["value"]["projections"].as_object() {
                    for (id, block) in blocks {
                        self.absorb_projection_block(id, block);
                    }
                }
                Ok(true)
            }
            Some("projection") => {
                let Some(id) = frame["sessionId"].as_str() else { return Ok(false) };
                let mut changed = false;
                for change in frame["changes"].as_array().into_iter().flatten() {
                    changed |= self.absorb_projection(id, change["key"].as_str().unwrap_or_default(), &change["val"]);
                }
                Ok(changed)
            }
            _ => Ok(false),
        }
    }

    fn absorb_projection_block(&mut self, id: &str, block: &Value) {
        if let Some(values) = block["values"].as_object() {
            for (key, value) in values {
                self.absorb_projection(id, key, value);
            }
        }
    }

    fn absorb_projection(&mut self, id: &str, key: &str, value: &Value) -> bool {
        let projected = self.projections.entry(id.to_owned()).or_default();
        match key {
            "title" => projected.title = value.as_str().map(str::to_owned),
            "sessionListMetadata" => {
                projected.blank = value["blank"].as_bool();
                projected.last_prompt_at = value["lastPromptAt"].as_f64();
            }
            _ => return false,
        }
        true
    }

    /// The list as the tree reads it: projection values merged over the
    /// summaries (`buildListSnapshot`): the `title` projection wins, a
    /// metadata `blank: false` clears blank, `lastPromptAt` advances the time.
    pub fn effective(&self) -> SessionList {
        let mut list = self.clone();
        for (id, summary) in list.by_id.iter_mut() {
            if let Some(projected) = self.projections.get(id) {
                if let Some(title) = projected.title.as_ref().filter(|title| !title.is_empty()) {
                    summary.title = title.clone();
                }
                if projected.blank == Some(false) {
                    summary.blank = false;
                }
                if let Some(at) = projected.last_prompt_at {
                    summary.updated_at = summary.updated_at.max(at);
                }
            }
        }
        list
    }

    pub fn main_view(&self) -> Option<&str> {
        self.by_id.values().find(|summary| summary.main_view).map(|summary| summary.id.as_str())
    }

    /// Mark the Session the main view shows (one at most).
    pub fn set_main_view(&mut self, id: Option<&str>) {
        for summary in self.by_id.values_mut() {
            summary.main_view = Some(summary.id.as_str()) == id;
        }
    }
}

/// Resolve the Workspace browser group that owns one Session.
pub fn owning_group_key(workspaces: &[WorkspaceView], session_id: &str) -> String {
    workspaces
        .iter()
        .find(|workspace| workspace.session_ids.iter().any(|id| id == session_id))
        .map_or_else(|| UNGROUPED_KEY.to_owned(), |workspace| workspace.workspace_id.clone())
}

/// The row that represents the main view's Session: the viewed Session, or
/// for a subagent or side Session its first ancestor of neither origin; a
/// missing parent or a lineage cycle stops at the last Session reached.
pub fn current_row_session_id(list: &SessionList) -> Option<String> {
    let mut session = list.by_id.values().find(|summary| summary.main_view)?;
    let mut seen = HashSet::new();
    while matches!(session.origin.as_deref(), Some("subagent" | "side")) && !seen.contains(&session.id) {
        let Some(parent_id) = &session.parent_id else { break };
        seen.insert(session.id.clone());
        let Some(parent) = list.by_id.get(parent_id) else { break };
        session = parent;
    }
    Some(session.id.clone())
}

/// Known members newest first, Session id as the tie-break.
pub fn order_by_recency(session_ids: &[String], summaries: &HashMap<String, SessionSummary>) -> Vec<String> {
    let mut members: Vec<(&String, f64)> =
        session_ids.iter().filter_map(|id| summaries.get(id).map(|summary| (id, summary.updated_at))).collect();
    members.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    members.into_iter().map(|(id, _)| id.clone()).collect()
}

/// Registry-global row state.
#[derive(Debug, Clone, Default)]
pub struct SessionRowState {
    pub pinned_session_ids: Vec<String>,
    pub archived_session_ids: Vec<String>,
    pub archived_filter: ArchivedFilter,
}

impl SessionRowState {
    pub fn from_workspaces(snapshot: &WorkspaceSnapshot) -> Self {
        Self {
            pinned_session_ids: snapshot.pinned_session_ids.clone(),
            archived_session_ids: snapshot.archived_session_ids.clone(),
            archived_filter: ArchivedFilter::Default,
        }
    }
}

/// Archived-row visibility: hidden (default), mixed in place, or only archives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArchivedFilter {
    #[default]
    Default,
    Show,
    Only,
}

/// Reconcile a saved manual order with current membership: saved entries
/// keep their relative order; missing members follow by pin, recency, and
/// archive status.
pub fn reconcile_manual_order(
    member_ids: &[String],
    saved_order: Option<&[String]>,
    summaries: &HashMap<String, SessionSummary>,
    row_state: Option<&SessionRowState>,
) -> Vec<String> {
    let members: HashSet<&String> = member_ids.iter().collect();
    let mut included: HashSet<String> = HashSet::new();
    let mut ordered = Vec::new();
    for key in saved_order.unwrap_or_default() {
        if !members.contains(key) || included.contains(key) {
            continue;
        }
        ordered.push(key.clone());
        included.insert(key.clone());
    }
    let archived: HashSet<&String> = row_state.map(|state| state.archived_session_ids.iter().collect()).unwrap_or_default();
    let mut pins = Vec::new();
    for id in row_state.map(|state| state.pinned_session_ids.as_slice()).unwrap_or_default() {
        if !members.contains(id) || included.contains(id) || archived.contains(id) || !summaries.contains_key(id) {
            continue;
        }
        pins.push(id.clone());
        included.insert(id.clone());
    }
    let rest: Vec<String> = member_ids.iter().filter(|id| !included.contains(*id)).cloned().collect();
    let (mut ordinary, mut archives) = (Vec::new(), Vec::new());
    for id in order_by_recency(&rest, summaries) {
        if archived.contains(&id) {
            archives.push(id);
        } else {
            ordinary.push(id);
        }
    }
    pins.into_iter().chain(ordered).chain(ordinary).chain(archives).collect()
}

/// Keep the selected blank placeholder ahead of the base order.
pub fn pin_current_blank(order: &[String], current_blank: Option<&str>) -> Vec<String> {
    match current_blank {
        None => order.to_vec(),
        Some(blank) => {
            std::iter::once(blank.to_owned()).chain(order.iter().filter(|id| id.as_str() != blank).cloned()).collect()
        }
    }
}

/// Ordinary Sessions show; of the blank ones only the current; subagent and
/// side Sessions never; archives per the filter.
fn session_visible(session: &SessionSummary, current: Option<&str>, archived: &HashSet<&String>, filter: ArchivedFilter) -> bool {
    if matches!(session.origin.as_deref(), Some("subagent" | "side")) {
        return false;
    }
    if session.blank && Some(session.id.as_str()) != current {
        return false;
    }
    match filter {
        ArchivedFilter::Default => !archived.contains(&session.id),
        ArchivedFilter::Show => true,
        ArchivedFilter::Only => archived.contains(&session.id),
    }
}

/// One top-level Session row.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionNode {
    pub id: String,
    /// Stored title, or empty: the renderer localizes blank and unnamed rows.
    pub title: String,
    pub blank: bool,
    pub running: bool,
    pub pinned: bool,
    pub archived: bool,
    pub updated_at: f64,
    pub cwd: Option<String>,
}

/// One Workspace group section.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupNode {
    pub key: String,
    pub workspace_id: Option<String>,
    pub cwd: Option<String>,
    pub label: String,
    pub session_count: usize,
    pub expanded: bool,
    pub contains_current: bool,
    /// Visible rows (empty while folded).
    pub sessions: Vec<SessionNode>,
}

/// The local viewing state the derivation reads.
#[derive(Debug, Clone, Default)]
pub struct TreeView {
    pub expanded_groups: Vec<String>,
    pub ungrouped_order: Option<Vec<String>>,
}

fn section_members<'a>(members: &[&'a SessionSummary], pinned: &HashSet<&String>, archived: &HashSet<&String>) -> Vec<&'a SessionSummary> {
    let mut placeholders = Vec::new();
    let mut leading = Vec::new();
    let mut rest = Vec::new();
    for member in members {
        if member.blank {
            placeholders.push(*member);
        } else if !archived.contains(&member.id) && pinned.contains(&member.id) {
            leading.push(*member);
        } else {
            rest.push(*member);
        }
    }
    placeholders.into_iter().chain(leading).chain(rest).collect()
}

fn session_node(session: &SessionSummary, pinned: &HashSet<&String>, archived: &HashSet<&String>) -> SessionNode {
    SessionNode {
        id: session.id.clone(),
        title: if session.blank { String::new() } else { session.title.trim().to_owned() },
        blank: session.blank,
        running: session.running,
        pinned: !archived.contains(&session.id) && pinned.contains(&session.id),
        archived: archived.contains(&session.id),
        updated_at: session.updated_at,
        cwd: session.cwd.clone().filter(|cwd| !cwd.is_empty()),
    }
}

/// Derive the Workspace browser groups (`deriveGroups`): one group per
/// Workspace in the caller's order with members in its `session_ids` order,
/// then the Ungrouped bucket for Sessions no Workspace accounts for.
pub fn derive_groups(list: &SessionList, workspaces: &[WorkspaceView], row_state: &SessionRowState, view: &TreeView) -> Vec<GroupNode> {
    let archived: HashSet<&String> = row_state.archived_session_ids.iter().collect();
    let pinned: HashSet<&String> = row_state.pinned_session_ids.iter().collect();
    let expanded: HashSet<&str> = view.expanded_groups.iter().map(String::as_str).collect();
    let current = current_row_session_id(list);
    let current_group = current.as_deref().map(|current| owning_group_key(workspaces, current));
    let filter = row_state.archived_filter;

    let mut groups: Vec<(String, Option<String>, Option<String>, String, Vec<&SessionSummary>)> = Vec::new();
    let mut accounted: HashSet<&String> = HashSet::new();
    for workspace in workspaces {
        let mut members = Vec::new();
        for id in &workspace.session_ids {
            // Membership may lead the list pull; the row appears when its summary lands.
            let Some(summary) = list.by_id.get(id) else { continue };
            accounted.insert(&summary.id);
            if session_visible(summary, current.as_deref(), &archived, filter) {
                members.push(summary);
            }
        }
        if filter == ArchivedFilter::Only && members.is_empty() {
            continue;
        }
        groups.push((
            workspace.workspace_id.clone(),
            Some(workspace.workspace_id.clone()),
            Some(workspace.path.clone()),
            workspace.title.clone(),
            members,
        ));
    }
    let stray: Vec<&SessionSummary> = list
        .ids
        .iter()
        .filter_map(|id| list.by_id.get(id))
        .filter(|summary| !accounted.contains(&summary.id) && session_visible(summary, current.as_deref(), &archived, filter))
        .collect();
    if !stray.is_empty() {
        let ids: Vec<String> = stray.iter().map(|summary| summary.id.clone()).collect();
        let order = match &view.ungrouped_order {
            None => order_by_recency(&ids, &list.by_id),
            Some(saved) => reconcile_manual_order(&ids, Some(saved), &list.by_id, None),
        };
        let members = order.iter().filter_map(|id| stray.iter().find(|summary| &summary.id == id).copied()).collect();
        groups.push((UNGROUPED_KEY.to_owned(), None, None, String::new(), members));
    }

    groups
        .into_iter()
        .map(|(key, workspace_id, cwd, label, members)| {
            let is_expanded = expanded.contains(key.as_str());
            GroupNode {
                session_count: members.len(),
                expanded: is_expanded,
                contains_current: current_group.as_deref() == Some(key.as_str()),
                sessions: if is_expanded {
                    section_members(&members, &pinned, &archived).into_iter().map(|s| session_node(s, &pinned, &archived)).collect()
                } else {
                    Vec::new()
                },
                key,
                workspace_id,
                cwd,
                label,
            }
        })
        .collect()
}

/// The browser's ordering step before the tree (`WorkspaceBrowser`'s
/// `orderedWorkspaces` in `updated` mode): members by recency, the current
/// blank first. Returns the reordered Workspaces and the Ungrouped order.
pub fn order_for_browser(list: &SessionList, workspaces: &[WorkspaceView]) -> (Vec<WorkspaceView>, Vec<String>) {
    let current_blank = list.by_id.values().find(|summary| summary.main_view && summary.blank).map(|s| s.id.as_str());
    let ordered = workspaces
        .iter()
        .map(|workspace| {
            let base = order_by_recency(&workspace.session_ids, &list.by_id);
            let blank = current_blank.filter(|blank| workspace.session_ids.iter().any(|id| id == blank));
            WorkspaceView { session_ids: pin_current_blank(&base, blank), ..workspace.clone() }
        })
        .collect();
    let accounted: HashSet<&String> = workspaces.iter().flat_map(|workspace| workspace.session_ids.iter()).collect();
    let loose: Vec<String> = list.ids.iter().filter(|id| !accounted.contains(id)).cloned().collect();
    let blank = current_blank.filter(|blank| loose.iter().any(|id| id == blank));
    (ordered, pin_current_blank(&order_by_recency(&loose, &list.by_id), blank))
}

/// Group expansion (`groupExpansion` in the view store): unset groups are
/// folded; the current Session's group opens once when it has no entry.
#[derive(Debug, Clone, Default)]
pub struct Expansion(HashMap<String, bool>);

impl Expansion {
    pub fn set(&mut self, key: &str, expanded: bool) {
        self.0.insert(key.to_owned(), expanded);
    }
    pub fn toggle(&mut self, key: &str) {
        let now = self.0.get(key).copied().unwrap_or(false);
        self.set(key, !now);
    }
    /// Open the current Session's group unless the user already chose.
    pub fn reveal(&mut self, current_group: Option<&str>) {
        if let Some(key) = current_group {
            self.0.entry(key.to_owned()).or_insert(true);
        }
    }
    /// Drop entries of groups that no longer exist (`retainAccountKeys`).
    pub fn retain(&mut self, keys: &[String]) {
        self.0.retain(|key, _| keys.contains(key));
    }
    pub fn expanded_groups(&self, workspaces: &[WorkspaceView]) -> Vec<String> {
        workspaces
            .iter()
            .map(|workspace| workspace.workspace_id.clone())
            .chain(std::iter::once(UNGROUPED_KEY.to_owned()))
            .filter(|key| self.0.get(key).copied().unwrap_or(false))
            .collect()
    }
}

/// The sidebar as the view renders it.
pub fn sidebar_groups(list: &SessionList, workspaces: &WorkspaceSnapshot, expansion: &mut Expansion) -> Vec<GroupNode> {
    let list = list.effective();
    let row_state = SessionRowState::from_workspaces(workspaces);
    let (ordered, ungrouped) = order_for_browser(&list, &workspaces.items);
    if let Some(current) = current_row_session_id(&list) {
        expansion.reveal(Some(&owning_group_key(&ordered, &current)));
    }
    let view = TreeView { expanded_groups: expansion.expanded_groups(&ordered), ungrouped_order: Some(ungrouped) };
    derive_groups(&list, &ordered, &row_state, &view)
}

/// Directory display label: the basename (either separator), the raw path
/// when it has none, or empty for the Ungrouped bucket.
pub fn workspace_label(cwd: Option<&str>) -> String {
    let Some(cwd) = cwd.filter(|cwd| !cwd.is_empty()) else { return String::new() };
    let trimmed = cwd.trim_end_matches(['/', '\\']);
    let base = trimmed.rsplit(['/', '\\']).next().unwrap_or("");
    if base.is_empty() { cwd.to_owned() } else { base.to_owned() }
}

#[cfg(test)]
mod tests {
    //! Cases from packages/client/ui-workspace/tests/tree.client.spec.ts.
    use super::*;

    fn summary(id: &str, updated_at: f64) -> SessionSummary {
        SessionSummary { id: id.into(), title: id.into(), updated_at, ..Default::default() }
    }
    fn list(items: Vec<SessionSummary>) -> SessionList {
        SessionList {
            ids: items.iter().map(|item| item.id.clone()).collect(),
            by_id: items.into_iter().map(|item| (item.id.clone(), item)).collect(),
            ready: true,
            ..Default::default()
        }
    }
    fn with_main(mut list: SessionList, id: &str) -> SessionList {
        list.by_id.get_mut(id).unwrap().main_view = true;
        list
    }
    fn workspace(id: &str, sessions: &[&str]) -> WorkspaceView {
        WorkspaceView {
            workspace_id: id.into(),
            path: format!("/projects/{id}"),
            title: id.into(),
            session_ids: sessions.iter().map(|s| s.to_string()).collect(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
            updated_at: "2026-01-01T00:00:00.000Z".into(),
        }
    }
    fn view(expanded: &[&str], ungrouped: Option<&[&str]>) -> TreeView {
        TreeView {
            expanded_groups: expanded.iter().map(|s| s.to_string()).collect(),
            ungrouped_order: ungrouped.map(|order| order.iter().map(|s| s.to_string()).collect()),
        }
    }
    fn rows(pinned: &[&str], archived: &[&str], filter: ArchivedFilter) -> SessionRowState {
        SessionRowState {
            pinned_session_ids: pinned.iter().map(|s| s.to_string()).collect(),
            archived_session_ids: archived.iter().map(|s| s.to_string()).collect(),
            archived_filter: filter,
        }
    }
    fn strings(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }
    fn ids(group: &GroupNode) -> Vec<&str> {
        group.sessions.iter().map(|s| s.id.as_str()).collect()
    }
    fn sub(id: &str, parent: &str, origin: &str) -> SessionSummary {
        SessionSummary { origin: Some(origin.into()), parent_id: Some(parent.into()), ..summary(id, 0.0) }
    }

    #[test]
    fn owning_group_key_returns_the_workspace_or_ungrouped() {
        let workspaces = [workspace("first", &["owned"])];
        assert_eq!(owning_group_key(&workspaces, "owned"), "first");
        assert_eq!(owning_group_key(&workspaces, "loose"), UNGROUPED_KEY);
    }

    #[test]
    fn current_row_resolves_subagent_and_side_ancestors() {
        let sessions = list(vec![summary("root", 1.0), sub("child", "root", "subagent"), sub("grandchild", "child", "subagent")]);
        assert_eq!(current_row_session_id(&sessions), None);
        assert_eq!(current_row_session_id(&with_main(sessions.clone(), "root")).as_deref(), Some("root"));
        assert_eq!(current_row_session_id(&with_main(sessions, "grandchild")).as_deref(), Some("root"));
        let sessions = list(vec![summary("root", 1.0), sub("side", "root", "side"), sub("agent", "side", "subagent"), sub("nested", "agent", "side")]);
        assert_eq!(current_row_session_id(&with_main(sessions, "nested")).as_deref(), Some("root"));
        assert_eq!(current_row_session_id(&with_main(list(vec![sub("orphan", "missing", "subagent")]), "orphan")).as_deref(), Some("orphan"));
        let cycle = list(vec![sub("a", "b", "subagent"), sub("b", "a", "subagent")]);
        assert_eq!(current_row_session_id(&with_main(cycle, "a")).as_deref(), Some("a"));
    }

    #[test]
    fn current_new_session_leads_pins() {
        let blank = SessionSummary { blank: true, ..summary("blank", 0.0) };
        let sessions = with_main(list(vec![summary("pin", 30.0), summary("ordinary", 20.0), blank]), "blank");
        let order = pin_current_blank(&sessions.ids, Some("blank"));
        let state = rows(&["pin"], &[], ArchivedFilter::Default);
        let order_refs: Vec<&str> = order.iter().map(String::as_str).collect();
        // workspace mode
        let groups = derive_groups(&sessions, &[workspace("alpha", &order_refs)], &state, &view(&["alpha"], Some(&order_refs)));
        assert_eq!(ids(&groups[0]), ["blank", "pin", "ordinary"]);
        // ungrouped mode
        let groups = derive_groups(&sessions, &[], &state, &view(&[UNGROUPED_KEY], Some(&order_refs)));
        assert_eq!(ids(&groups[0]), ["blank", "pin", "ordinary"]);
    }

    #[test]
    fn recency_order_with_identity_tie_break() {
        let summaries = list(vec![summary("tie-b", 20.0), summary("older", 10.0), summary("tie-a", 20.0)]).by_id;
        assert_eq!(order_by_recency(&strings(&["unknown", "tie-b", "older", "tie-a"]), &summaries), ["tie-a", "tie-b", "older"]);
    }

    #[test]
    fn manual_order_reconciles_saved_slots_and_appends_by_recency() {
        let summaries = list(vec![summary("kept", 1.0), summary("newer", 30.0), summary("older", 20.0)]).by_id;
        let order = reconcile_manual_order(
            &strings(&["saved-without-summary", "kept", "newer", "older", "new-without-summary"]),
            Some(&strings(&["departed", "saved-without-summary", "kept"])),
            &summaries,
            None,
        );
        assert_eq!(order, ["saved-without-summary", "kept", "newer", "older"]);
    }

    #[test]
    fn manual_order_supplements_pins_first_and_archives_last() {
        let sessions = list(vec![
            summary("saved-archive", 80.0), summary("saved-plain", 1.0), summary("saved-pin", 2.0),
            summary("pin-a", 5.0), summary("pin-b", 6.0), summary("new-plain", 100.0),
            summary("archive-newer", 90.0), summary("archive-older", 10.0), summary("both", 50.0),
            summary("outside", 200.0),
        ]);
        let mut members: Vec<String> = sessions.ids.iter().filter(|id| *id != "outside").cloned().collect();
        members.push("pending-pin".into());
        let saved = strings(&["saved-archive", "saved-plain", "saved-pin"]);
        let state = rows(
            &["outside", "pin-b", "saved-pin", "both", "pin-a", "pending-pin"],
            &["archive-older", "saved-archive", "both", "archive-newer"],
            ArchivedFilter::Default,
        );
        let complete = reconcile_manual_order(&members, Some(&saved), &sessions.by_id, Some(&state));
        assert_eq!(complete, ["pin-b", "pin-a", "saved-archive", "saved-plain", "saved-pin", "new-plain", "archive-newer", "both", "archive-older"]);
        assert_eq!(reconcile_manual_order(&members, Some(&complete), &sessions.by_id, Some(&state)), complete);
    }

    #[test]
    fn groups_keep_caller_workspace_and_member_order() {
        let sessions = list(vec![summary("newer", 20.0), summary("older", 10.0)]);
        let groups = derive_groups(&sessions, &[workspace("first", &["older", "newer"]), workspace("empty", &[])], &SessionRowState::default(), &view(&["first"], None));
        assert_eq!(groups.iter().map(|g| g.key.as_str()).collect::<Vec<_>>(), ["first", "empty"]);
        assert_eq!(ids(&groups[0]), ["older", "newer"]);
    }

    #[test]
    fn only_unaccounted_sessions_trail_in_ungrouped() {
        let sessions = list(vec![SessionSummary { cwd: Some("/projects/first".into()), ..summary("owned", 1.0) }, SessionSummary { cwd: Some("/other".into()), ..summary("loose", 9.0) }]);
        let groups = derive_groups(&sessions, &[workspace("first", &["owned"])], &SessionRowState::default(), &view(&[UNGROUPED_KEY], None));
        assert_eq!(groups.iter().map(|g| g.key.as_str()).collect::<Vec<_>>(), ["first", UNGROUPED_KEY]);
        assert_eq!(ids(&groups[1]), ["loose"]);
    }

    #[test]
    fn stored_ungrouped_order_then_new_loose_sessions_by_recency() {
        let sessions = list(vec![summary("one", 3.0), summary("two", 2.0), summary("new", 4.0)]);
        let groups = derive_groups(&sessions, &[], &SessionRowState::default(), &view(&[UNGROUPED_KEY], Some(&["two", "stale", "two"])));
        assert_eq!(ids(&groups[0]), ["two", "new", "one"]);
    }

    #[test]
    fn only_the_current_blank_shows_and_counts() {
        let current_blank = SessionSummary { blank: true, main_view: true, ..summary("current-blank", 5.0) };
        let stale_blank = SessionSummary { blank: true, ..summary("stale-blank", 4.0) };
        let sessions = list(vec![summary("shown", 3.0), current_blank, stale_blank]);
        let groups = derive_groups(&sessions, &[workspace("first", &["shown", "current-blank", "stale-blank"])], &SessionRowState::default(), &view(&["first"], None));
        assert_eq!(ids(&groups[0]), ["current-blank", "shown"]);
        let blank = &groups[0].sessions[0];
        assert_eq!((blank.title.as_str(), blank.blank), ("", true));
        assert!(!groups[0].sessions[1].blank);
        assert_eq!(groups[0].session_count, 2);
        let stray = derive_groups(&list(vec![SessionSummary { blank: true, ..summary("stray", 2.0) }]), &[workspace("first", &[])], &SessionRowState::default(), &view(&[], None));
        assert_eq!(stray.iter().map(|g| g.key.as_str()).collect::<Vec<_>>(), ["first"]);
    }

    #[test]
    // Ours (the original covers it through deriveFlat and search).
    fn subagent_and_side_sessions_never_list() {
        let sessions = list(vec![summary("parent", 2.0), sub("child", "parent", "subagent"), sub("aside", "parent", "side")]);
        let groups = derive_groups(&sessions, &[], &SessionRowState::default(), &view(&[UNGROUPED_KEY], None));
        assert_eq!(ids(&groups[0]), ["parent"]);
    }

    #[test]
    fn membership_may_arrive_before_its_summary() {
        let sessions = list(vec![summary("known", 1.0)]);
        let groups = derive_groups(&sessions, &[workspace("first", &["pending", "known"])], &SessionRowState::default(), &view(&["first"], None));
        assert_eq!(ids(&groups[0]), ["known"]);
        assert_eq!(groups.len(), 1);
    }

    #[test]
    fn archived_sessions_hide_from_groups_and_ungrouped() {
        let sessions = list(vec![
            SessionSummary { cwd: Some("/projects/first".into()), ..summary("kept", 1.0) },
            SessionSummary { cwd: Some("/projects/first".into()), ..summary("gone", 2.0) },
            SessionSummary { cwd: Some("/other".into()), ..summary("loose-gone", 3.0) },
        ]);
        let groups = derive_groups(&sessions, &[workspace("first", &["kept", "gone"])], &rows(&[], &["gone", "loose-gone"], ArchivedFilter::Default), &view(&["first", UNGROUPED_KEY], None));
        assert_eq!(groups.iter().map(|g| g.key.as_str()).collect::<Vec<_>>(), ["first"]);
        assert_eq!(ids(&groups[0]), ["kept"]);
        assert_eq!(groups[0].session_count, 1);
    }

    #[test]
    fn expanded_groups_lead_with_pins_in_supplied_order() {
        let sessions = list(vec![summary("a", 4.0), summary("b", 3.0), summary("c", 2.0), summary("d", 1.0)]);
        let groups = derive_groups(&sessions, &[workspace("first", &["a", "c", "b", "d"])], &rows(&["c", "b"], &[], ArchivedFilter::Default), &view(&["first"], None));
        let got: Vec<_> = groups[0].sessions.iter().map(|n| (n.id.as_str(), n.pinned)).collect();
        assert_eq!(got, [("c", true), ("b", true), ("a", false), ("d", false)]);
        let folded = derive_groups(&sessions, &[workspace("first", &["a", "c", "b", "d"])], &SessionRowState::default(), &view(&[], None));
        assert!(folded[0].sessions.is_empty() && !folded[0].expanded);
        assert_eq!(folded[0].session_count, 4);
    }

    #[test]
    fn shown_archives_keep_their_place_and_are_never_pinned() {
        let sessions = list(vec![summary("top", 3.0), summary("mid", 2.0), summary("low", 1.0)]);
        let groups = derive_groups(&sessions, &[workspace("first", &["top", "mid", "low"])], &rows(&["mid"], &["mid"], ArchivedFilter::Show), &view(&["first"], None));
        let got: Vec<_> = groups[0].sessions.iter().map(|n| (n.id.as_str(), n.pinned, n.archived)).collect();
        assert_eq!(got, [("top", false, false), ("mid", false, true), ("low", false, false)]);
    }

    #[test]
    fn the_only_filter_drops_workspaces_without_visible_members() {
        let sessions = list(vec![summary("stored", 2.0), summary("live", 1.0)]);
        let groups = derive_groups(&sessions, &[workspace("full", &["stored", "live"]), workspace("empty", &["live"])], &rows(&[], &["stored"], ArchivedFilter::Only), &view(&["full", "empty"], None));
        assert_eq!(groups.iter().map(|g| g.key.as_str()).collect::<Vec<_>>(), ["full"]);
        assert_eq!(ids(&groups[0]), ["stored"]);
        for (filter, count) in [(ArchivedFilter::Default, 0), (ArchivedFilter::Show, 1)] {
            let sessions = list(vec![summary("stored", 1.0)]);
            let groups = derive_groups(&sessions, &[workspace("empty", &["stored"])], &rows(&[], &["stored"], filter), &view(&["empty"], None));
            assert_eq!(groups.iter().map(|g| (g.key.as_str(), g.session_count)).collect::<Vec<_>>(), [("empty", count)]);
        }
    }

    #[test]
    fn current_group_is_marked_for_workspaces_and_ungrouped() {
        let sessions = with_main(list(vec![summary("owned", 1.0), summary("loose", 2.0)]), "owned");
        let groups = derive_groups(&sessions, &[workspace("w", &["owned"])], &SessionRowState::default(), &view(&[], None));
        assert_eq!(groups.iter().map(|g| g.contains_current).collect::<Vec<_>>(), [true, false]);
        let sessions = with_main(list(vec![summary("owned", 1.0), summary("loose", 2.0)]), "loose");
        let groups = derive_groups(&sessions, &[workspace("w", &["owned"])], &SessionRowState::default(), &view(&[], None));
        assert_eq!(groups.iter().map(|g| g.contains_current).collect::<Vec<_>>(), [false, true]);
    }

    #[test]
    fn workspace_label_uses_basenames() {
        assert_eq!(workspace_label(None), "");
        assert_eq!(workspace_label(Some("")), "");
        assert_eq!(workspace_label(Some("/projects/demo/")), "demo");
        assert_eq!(workspace_label(Some("C:\\projects\\demo\\")), "demo");
        assert_eq!(workspace_label(Some("/")), "/");
    }

    #[test]
    fn unnamed_history_titles_stay_empty() {
        let sessions = list(vec![SessionSummary { title: "   ".into(), ..summary("s", 1.0) }]);
        let groups = derive_groups(&sessions, &[], &SessionRowState::default(), &view(&[UNGROUPED_KEY], None));
        assert_eq!(groups[0].sessions[0].title, "");
    }

    // Ours: the list mirror (manager.ts handlers), not a tree.ts case.
    #[test]
    fn live_list_follows_host_events_and_control_frames() {
        let mut sessions = SessionList::default();
        sessions
            .apply_list(r#"{"ok":true,"value":{"items":[{"sessionId":"s1","updatedAt":1,"running":false,"blank":true,"agentAvailable":true}]}}"#)
            .unwrap();
        assert!(sessions.ready && sessions.by_id["s1"].blank);
        sessions.set_main_view(Some("s1"));
        let added = r#"{"type":"emit","event":"api-session/added","args":[{"sessionId":"s2","updatedAt":5,"running":false,"blank":false,"agentAvailable":true}]}"#;
        assert!(sessions.apply_event(added).unwrap());
        assert!(sessions.apply_event(r#"{"type":"emit","event":"api-session/status","args":["s1",true]}"#).unwrap());
        assert!(sessions.by_id["s1"].running && !sessions.by_id["s1"].blank);
        assert!(sessions.apply_event(r#"{"type":"emit","event":"api-session/activity","args":["s1",9]}"#).unwrap());
        assert_eq!(sessions.by_id["s1"].updated_at, 9.0);
        sessions.apply_control(r#"{"type":"projection","sessionId":"s1","seq":3,"changes":[{"key":"title","val":"안녕"}]}"#).unwrap();
        assert_eq!(sessions.effective().by_id["s1"].title, "안녕");
        assert_eq!(order_by_recency(&sessions.ids, &sessions.effective().by_id), ["s1", "s2"]);
        assert!(sessions.apply_event(r#"{"type":"emit","event":"api-session/removed","args":["s2"]}"#).unwrap());
        assert_eq!(sessions.ids, ["s1"]);
        // A re-list keeps the main view and the projected title.
        sessions.apply_list(r#"{"ok":true,"value":{"items":[{"sessionId":"s1","updatedAt":9,"running":false,"blank":false}]}}"#).unwrap();
        assert_eq!(sessions.main_view(), Some("s1"));
        assert_eq!(sessions.effective().by_id["s1"].title, "안녕");
        assert!(!sessions.apply_event(r#"{"type":"ready","clientId":"x"}"#).unwrap());
    }

    // Ours: manager.ts's list mutation log (`recordMutation` replayed over a pull).
    #[test]
    fn events_during_a_pull_are_replayed_over_its_answer() {
        let mut sessions = SessionList::default();
        sessions.begin_pull();
        sessions
            .apply_event(r#"{"type":"emit","event":"api-session/added","args":[{"sessionId":"late","updatedAt":5,"running":true,"blank":false}]}"#)
            .unwrap();
        // The pull was cut before `late` existed.
        sessions.apply_list(r#"{"ok":true,"value":{"items":[{"sessionId":"early","updatedAt":1,"running":false,"blank":false}]}}"#).unwrap();
        assert_eq!(sessions.ids, ["early", "late"]);
        assert!(sessions.by_id["late"].running);
        // A malformed answer keeps recording; the next good one replays.
        sessions.begin_pull();
        sessions.apply_event(r#"{"type":"emit","event":"api-session/status","args":["late",false]}"#).unwrap();
        assert!(sessions.apply_list("{}").is_err());
        sessions.apply_list(r#"{"ok":true,"value":{"items":[{"sessionId":"late","updatedAt":5,"running":true}]}}"#).unwrap();
        assert!(!sessions.by_id["late"].running, "the replay survived the bad answer");
        // Recording stops with the answer.
        sessions.apply_event(r#"{"type":"emit","event":"api-session/removed","args":["late"]}"#).unwrap();
        sessions.apply_list(r#"{"ok":true,"value":{"items":[{"sessionId":"early","updatedAt":1}]}}"#).unwrap();
        assert_eq!(sessions.ids, ["early"]);
    }

    // Ours: WorkspaceBrowser's reveal effect (`Object.hasOwn(groupExpansion, currentGroup)`).
    #[test]
    fn the_current_group_opens_once_and_keeps_the_users_choice() {
        let mut expansion = Expansion::default();
        let sessions = with_main(list(vec![summary("s", 1.0)]), "s");
        let snapshot = WorkspaceSnapshot { items: vec![workspace("w", &["s"]), workspace("v", &[])], ..Default::default() };
        let groups = sidebar_groups(&sessions, &snapshot, &mut expansion);
        assert_eq!(groups.iter().map(|g| g.expanded).collect::<Vec<_>>(), [true, false]);
        expansion.toggle("w");
        let groups = sidebar_groups(&sessions, &snapshot, &mut expansion);
        assert!(!groups[0].expanded, "a folded current group stays folded");
    }
}
