//! The `agentTeam` Session projection (packages/team/agent-team/src/
//! projection.ts): the saved Team mode and the task board folded from the
//! committed log of the Session that roots the Team, plus its client view.
//!
//! The persisted-record schemas are the original's zod schemas, checked
//! here by hand: a record that fails one records
//! `persisted Agent Teams <type> payload is invalid` as the state's
//! `failure`, after which task records are ignored and tasks stay at the
//! last valid state (mode selections still apply).
use super::task_graph::assert_task_graph_candidate;
use super::task_view::project_task_view;
use super::types::{TaskSnapshot, TaskStatus};
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{Map, Value};
use std::sync::Arc;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// `TeamProjectionState`: the Team owned by the projected Session.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamProjectionState {
    /// The inherited (forked) prefix whose mode records are not this Team's.
    pub inherited_event_count: u64,
    /// Saved selection; absent until an explicit selection or a task record.
    pub enabled: Option<bool>,
    /// `TeamId`: the projected root Session's id.
    pub id: String,
    /// Mode changes keep this allocation (the original keeps the reference).
    pub tasks: Arc<Vec<TaskSnapshot>>,
    pub next_task_number: u64,
    pub failure: Option<String>,
}

/// `emptyTeamState(rootId, inheritedEventCount)`.
pub fn empty_team_state(root_id: &str, inherited_event_count: u64) -> TeamProjectionState {
    TeamProjectionState {
        inherited_event_count,
        enabled: None,
        id: root_id.to_owned(),
        tasks: Arc::new(Vec::new()),
        next_task_number: 1,
        failure: None,
    }
}

fn safe_integer(value: &Value, min: f64) -> Option<u64> {
    let number = value.as_f64()?;
    (number.is_finite() && number.fract() == 0.0 && number >= min && number <= MAX_SAFE_INTEGER).then_some(number as u64)
}

fn non_empty_string(value: &Value) -> Option<String> {
    value.as_str().filter(|text| !text.is_empty()).map(str::to_owned)
}

/// The numeric suffix of a `task-<digits>` id, as `Number(digits)`.
fn numeric_suffix(id: &str) -> Option<f64> {
    let digits = id.strip_prefix("task-")?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(digits.parse::<f64>().unwrap_or(f64::INFINITY))
}

/// `teamTaskIdSchema`: a non-empty string whose numeric suffix, if any, is a
/// safe integer.
fn task_id(value: &Value) -> Option<String> {
    let id = non_empty_string(value)?;
    match numeric_suffix(&id) {
        Some(number) if number > MAX_SAFE_INTEGER => None,
        _ => Some(id),
    }
}

fn string_array(value: &Value, item: impl Fn(&Value) -> Option<String>) -> Option<Vec<String>> {
    value.as_array()?.iter().map(item).collect()
}

const TASK_KEYS: [&str; 9] =
    ["id", "revision", "subject", "description", "status", "ownerId", "ownerName", "blockedBy", "writeScopes"];

/// `teamTaskSnapshotSchema` (strict, with the owner-name refinement).
pub fn parse_task_snapshot(value: &Value) -> Option<TaskSnapshot> {
    let record = value.as_object()?;
    if record.keys().any(|key| !TASK_KEYS.contains(&key.as_str())) {
        return None;
    }
    let owner_id = match record.get("ownerId") {
        None => None,
        Some(owner) => Some(non_empty_string(owner)?),
    };
    let owner_name = match record.get("ownerName") {
        None => None,
        Some(name) => Some(non_empty_string(name)?),
    };
    if owner_name.is_some() && owner_id.is_none() {
        return None;
    }
    Some(TaskSnapshot {
        id: task_id(record.get("id")?)?,
        revision: safe_integer(record.get("revision")?, 1.0)?,
        subject: record.get("subject")?.as_str()?.to_owned(),
        description: record.get("description")?.as_str()?.to_owned(),
        status: TaskStatus::parse(record.get("status")?.as_str()?)?,
        owner_id,
        owner_name,
        blocked_by: string_array(record.get("blockedBy")?, task_id)?,
        write_scopes: string_array(record.get("writeScopes")?, |item| item.as_str().map(str::to_owned))?,
    })
}

/// `teamTaskEventSchema` (strict): `{ version: 2, teamId, task }`.
fn parse_task_event(value: &Value) -> Option<TaskSnapshot> {
    let record = value.as_object()?;
    if record.keys().any(|key| !matches!(key.as_str(), "version" | "teamId" | "task")) {
        return None;
    }
    if record.get("version")?.as_f64()? != 2.0 {
        return None;
    }
    non_empty_string(record.get("teamId")?)?;
    parse_task_snapshot(record.get("task")?)
}

fn invalid(kind: &str) -> String {
    format!("persisted Agent Teams {kind} payload is invalid")
}

/// `applyProjectionEvent(state, event)`.
pub fn apply_event(state: &TeamProjectionState, event: &Value) -> TeamProjectionState {
    match apply_or_fail(state, event) {
        Ok(next) => next,
        Err(message) => TeamProjectionState {
            failure: Some(state.failure.clone().unwrap_or(message)),
            ..state.clone()
        },
    }
}

fn apply_or_fail(state: &TeamProjectionState, event: &Value) -> Result<TeamProjectionState, String> {
    let kind = event["type"].as_str().unwrap_or_default();
    if kind == "team/mode" {
        if event["seq"].as_f64().unwrap_or(0.0) < state.inherited_event_count as f64 {
            return Ok(state.clone());
        }
        // `z.object({ enabled: z.boolean() }).strict()`.
        let data = event.get("data").and_then(Value::as_object).ok_or_else(|| invalid(kind))?;
        let enabled = match (data.len(), data.get("enabled")) {
            (1, Some(Value::Bool(enabled))) => *enabled,
            _ => return Err(invalid(kind)),
        };
        return Ok(TeamProjectionState { enabled: Some(enabled), ..state.clone() });
    }
    if state.failure.is_some() || kind != "team/task" {
        return Ok(state.clone());
    }
    let data = event.get("data").unwrap_or(&Value::Null);
    // `teamEventSelectorSchema` (loose): `{ version, teamId }`.
    let selector = data.as_object().and_then(|record| {
        let version = safe_integer(record.get("version")?, 0.0)?;
        let team_id = non_empty_string(record.get("teamId")?)?;
        Some((version, team_id))
    });
    let (version, team_id) = selector.ok_or_else(|| invalid(kind))?;
    if team_id != state.id {
        return Ok(state.clone());
    }
    if version != 2 {
        return Err(format!("unsupported Agent Teams event version {version}"));
    }
    let task = parse_task_event(data).ok_or_else(|| invalid(kind))?;
    apply_task(state, task)
}

fn apply_task(state: &TeamProjectionState, task: TaskSnapshot) -> Result<TeamProjectionState, String> {
    let index = state.tasks.iter().position(|candidate| candidate.id == task.id);
    match index.map(|at| &state.tasks[at]) {
        None if task.revision != 1 => return Err(format!("team task \"{}\" must begin at revision 1", task.id)),
        Some(prior) if task.revision != prior.revision + 1 => {
            return Err(format!("team task \"{}\" revision is not contiguous", task.id));
        }
        _ => {}
    }
    assert_task_graph_candidate(&state.tasks, &task).map_err(|error| error.message)?;
    let mut next_task_number = state.next_task_number;
    if let Some(number) = numeric_suffix(&task.id) {
        let number = number as u64;
        let candidate = if number as f64 == MAX_SAFE_INTEGER { number } else { number + 1 };
        next_task_number = next_task_number.max(candidate);
    }
    let mut tasks = (*state.tasks).clone();
    match index {
        Some(at) => tasks[at] = task,
        None => tasks.push(task),
    }
    Ok(TeamProjectionState {
        enabled: Some(state.enabled.unwrap_or(true)),
        tasks: Arc::new(tasks),
        next_task_number,
        ..state.clone()
    })
}

/// `teamProjectionView(state)`: the `agentTeam` wire value — the saved
/// selection, the non-deleted task board and any projection failure.
pub fn team_projection_view(state: &TeamProjectionState) -> Value {
    let mut map = Map::new();
    map.insert("enabled".into(), (state.enabled == Some(true)).into());
    map.insert(
        "tasks".into(),
        Value::Array(
            state
                .tasks
                .iter()
                .filter(|task| task.status != TaskStatus::Deleted)
                .map(|task| project_task_view(&state.tasks, task).to_json())
                .collect(),
        ),
    );
    if let Some(failure) = &state.failure {
        map.insert("failure".into(), failure.clone().into());
    }
    Value::Object(map)
}

/// `teamProjectionDefinition`: key `agentTeam`, state version 7.
pub struct TeamProjectionDefinition;

impl ProjectionDefinition for TeamProjectionDefinition {
    type State = TeamProjectionState;
    fn key(&self) -> &'static str {
        "agentTeam"
    }
    fn state_version(&self) -> u32 {
        7
    }
    fn init(&self, header: &Value, inherited_event_count: u64) -> TeamProjectionState {
        empty_team_state(header["id"].as_str().unwrap_or_default(), inherited_event_count)
    }
    fn apply(&self, state: &mut TeamProjectionState, event: &Value) {
        *state = apply_event(state, event);
    }
}
