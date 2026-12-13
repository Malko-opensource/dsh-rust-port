//! `@deepseek-ai/dsh-goal` (packages/goal/goal): same-session goals as
//! event-sourced state (`goal/change`), compare-and-set mutations, and
//! process-local continuation activation (`ctx.goals`).
//!
//! - `fold.ts` → [`decode_goal_change`], [`apply_goal_event`], [`fold_goal`].
//! - `index.ts` → [`apply_goal_projection`] (the `goal` projection unit) and
//!   [`GoalService`] with the `goal/changed` and `goal/activation-changed`
//!   events.
//!
//! The projection is read through `interim_host::SessionProjections`.
use super::interim_host::{
    is_live, on_session_event, publishing, session_of, ProjectionDefinition, ProjectionHandle,
    SessionProjections, SurfaceOp, REENTRANT_APPEND,
};
use super::dispatcher::Dispatchers;
use super::{js_number, js_trim, safe_integer, HarnessError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::AgentCreated;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, Event, ServiceBridge};
use serde_json::{json, Map, Value};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, LazyLock, Mutex};

/// `GOAL_CHANGE_VERSION`.
pub const GOAL_CHANGE_VERSION: i64 = 1;

const SNAPSHOT_OPERATIONS: [&str; 6] = ["create", "edit", "pause", "resume", "complete", "block"];
const PHASES: [&str; 4] = ["active", "paused", "blocked", "complete"];

static KEBAB: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new("^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$").expect("kebab pattern"));

/// `GoalError` with its `GoalErrorCode`.
pub fn goal_error(message: impl Into<String>, code: &str) -> HarnessError {
    HarnessError::new("GoalError", message, code)
}

/// `GoalBlockReason`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockReason {
    pub code: String,
    pub message: String,
}

/// `GoalRef`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalRef {
    pub id: String,
    pub revision: i64,
}

impl GoalRef {
    pub fn to_json(&self) -> Value {
        json!({"id": self.id, "revision": self.revision})
    }
}

/// `GoalSnapshot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalSnapshot {
    pub id: String,
    pub revision: i64,
    pub objective: String,
    pub phase: String,
    pub blocked_reason: Option<BlockReason>,
    pub max_goal_rounds: i64,
}

impl GoalSnapshot {
    pub fn goal_ref(&self) -> GoalRef {
        GoalRef {
            id: self.id.clone(),
            revision: self.revision,
        }
    }
    fn fields(&self, map: &mut Map<String, Value>) {
        map.insert("id".into(), self.id.clone().into());
        map.insert("revision".into(), self.revision.into());
        map.insert("objective".into(), self.objective.clone().into());
        map.insert("phase".into(), self.phase.clone().into());
        map.insert("maxGoalRounds".into(), self.max_goal_rounds.into());
        if let Some(reason) = &self.blocked_reason {
            map.insert(
                "blockedReason".into(),
                json!({"code": reason.code, "message": reason.message}),
            );
        }
    }
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        self.fields(&mut map);
        Value::Object(map)
    }
}

/// `GoalView`: the snapshot plus replay counters and live activation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalView {
    pub goal: GoalSnapshot,
    pub rounds_started: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub activation: &'static str,
}

impl GoalView {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        self.goal.fields(&mut map);
        map.insert("roundsStarted".into(), self.rounds_started.into());
        map.insert("createdAt".into(), self.created_at.into());
        map.insert("updatedAt".into(), self.updated_at.into());
        map.insert("activation".into(), self.activation.into());
        Value::Object(map)
    }
}

/// `GoalChangeMeta`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoalChange {
    Snapshot {
        operation: String,
        goal: GoalSnapshot,
        rounds_started: i64,
        created_at: i64,
        updated_at: i64,
    },
    Clear {
        cleared: GoalRef,
        cleared_at: i64,
    },
}

impl GoalChange {
    pub fn operation(&self) -> &str {
        match self {
            Self::Snapshot { operation, .. } => operation,
            Self::Clear { .. } => "clear",
        }
    }
    /// `goalChangeRef(change)`.
    pub fn goal_ref(&self) -> GoalRef {
        match self {
            Self::Snapshot { goal, .. } => goal.goal_ref(),
            Self::Clear { cleared, .. } => cleared.clone(),
        }
    }
    pub fn to_json(&self) -> Value {
        match self {
            Self::Snapshot {
                operation,
                goal,
                rounds_started,
                created_at,
                updated_at,
            } => json!({
                "kind": "goal/change",
                "version": GOAL_CHANGE_VERSION,
                "operation": operation,
                "goal": goal.to_json(),
                "roundsStarted": rounds_started,
                "createdAt": created_at,
                "updatedAt": updated_at,
            }),
            Self::Clear {
                cleared,
                cleared_at,
            } => json!({
                "kind": "goal/change",
                "version": GOAL_CHANGE_VERSION,
                "operation": "clear",
                "cleared": cleared.to_json(),
                "clearedAt": cleared_at,
            }),
        }
    }
}

fn sorted_keys(value: &Map<String, Value>) -> String {
    let keys: BTreeSet<Vec<u16>> = value.keys().map(|key| key.encode_utf16().collect()).collect();
    keys.into_iter()
        .map(|key| String::from_utf16_lossy(&key))
        .collect::<Vec<_>>()
        .join(",")
}

/// JavaScript `String(value)` for a decoded field.
fn js_string(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(number)) => js_number(number.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(flag)) => flag.to_string(),
        Some(Value::Array(_)) => "[array]".into(),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

fn positive_integer(value: Option<&Value>, field: &str) -> Result<i64, String> {
    match value.and_then(safe_integer) {
        Some(number) if number >= 1 => Ok(number),
        _ => Err(format!("goal change {field} must be a positive safe integer")),
    }
}

fn non_negative_integer(value: Option<&Value>, field: &str) -> Result<i64, String> {
    match value.and_then(safe_integer) {
        Some(number) if number >= 0 => Ok(number),
        _ => Err(format!("goal change {field} must be a non-negative safe integer")),
    }
}

fn normalized_text(value: Option<&Value>) -> Option<&str> {
    let text = value?.as_str()?;
    (!js_trim(text).is_empty() && js_trim(text) == text).then_some(text)
}

fn decode_block_reason(value: Option<&Value>) -> Result<BlockReason, String> {
    let record = value
        .and_then(Value::as_object)
        .filter(|record| sorted_keys(record) == "code,message")
        .ok_or("goal change goal.blockedReason must have exactly code and message fields")?;
    let code = record["code"]
        .as_str()
        .filter(|code| KEBAB.is_match(code))
        .ok_or("goal change goal.blockedReason.code must be lower-kebab-case")?;
    let message = normalized_text(record.get("message"))
        .ok_or("goal change goal.blockedReason.message must be non-empty and normalized")?;
    Ok(BlockReason {
        code: code.to_owned(),
        message: message.to_owned(),
    })
}

fn decode_snapshot(value: Option<&Value>) -> Result<GoalSnapshot, String> {
    let record = value
        .and_then(Value::as_object)
        .ok_or("goal change goal must be a record")?;
    let id = record
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or("goal change goal.id must be a non-empty string")?;
    let objective = normalized_text(record.get("objective"))
        .ok_or("goal change goal.objective must be non-empty and normalized")?;
    let phase = record
        .get("phase")
        .and_then(Value::as_str)
        .filter(|phase| PHASES.contains(phase))
        .ok_or("goal change goal.phase is invalid")?;
    let expected = if phase == "blocked" {
        "blockedReason,id,maxGoalRounds,objective,phase,revision"
    } else {
        "id,maxGoalRounds,objective,phase,revision"
    };
    if sorted_keys(record) != expected {
        return Err(format!(
            "goal change goal for phase {phase} must have exactly {expected} fields"
        ));
    }
    let revision = positive_integer(record.get("revision"), "goal.revision")?;
    let max_goal_rounds = positive_integer(record.get("maxGoalRounds"), "goal.maxGoalRounds")?;
    let blocked_reason = if phase == "blocked" {
        Some(decode_block_reason(record.get("blockedReason"))?)
    } else {
        None
    };
    Ok(GoalSnapshot {
        id: id.to_owned(),
        revision,
        objective: objective.to_owned(),
        phase: phase.to_owned(),
        blocked_reason,
        max_goal_rounds,
    })
}

fn decode_ref(value: Option<&Value>) -> Result<GoalRef, String> {
    let record = value
        .and_then(Value::as_object)
        .filter(|record| sorted_keys(record) == "id,revision")
        .ok_or("goal clear tombstone must have exactly id and revision fields")?;
    let id = record["id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("goal clear tombstone id must be a non-empty string")?;
    Ok(GoalRef {
        id: id.to_owned(),
        revision: positive_integer(record.get("revision"), "cleared.revision")?,
    })
}

/// `decodeGoalChange(value)`: `Ok(None)` for a value of another kind.
pub fn decode_goal_change(value: &Value) -> Result<Option<GoalChange>, String> {
    let Some(record) = value.as_object() else {
        return Ok(None);
    };
    if record.get("kind").and_then(Value::as_str) != Some("goal/change") {
        return Ok(None);
    }
    if record.get("version").and_then(Value::as_f64) != Some(GOAL_CHANGE_VERSION as f64) {
        return Err(format!(
            "unsupported goal change version {}",
            js_string(record.get("version"))
        ));
    }
    if record.get("operation").and_then(Value::as_str) == Some("clear") {
        let allowed = "cleared,clearedAt,kind,operation,version";
        if sorted_keys(record) != allowed {
            return Err(format!("goal clear change must have exactly {allowed} fields"));
        }
        return Ok(Some(GoalChange::Clear {
            cleared: decode_ref(record.get("cleared"))?,
            cleared_at: non_negative_integer(record.get("clearedAt"), "clearedAt")?,
        }));
    }
    let operation = record
        .get("operation")
        .and_then(Value::as_str)
        .filter(|operation| SNAPSHOT_OPERATIONS.contains(operation))
        .ok_or("goal change operation is invalid")?;
    let allowed = "createdAt,goal,kind,operation,roundsStarted,updatedAt,version";
    if sorted_keys(record) != allowed {
        return Err(format!("goal snapshot change must have exactly {allowed} fields"));
    }
    let created_at = non_negative_integer(record.get("createdAt"), "createdAt")?;
    let updated_at = non_negative_integer(record.get("updatedAt"), "updatedAt")?;
    if updated_at < created_at {
        return Err("goal change updatedAt cannot precede createdAt".into());
    }
    let goal = decode_snapshot(record.get("goal"))?;
    Ok(Some(GoalChange::Snapshot {
        operation: operation.to_owned(),
        goal,
        rounds_started: non_negative_integer(record.get("roundsStarted"), "roundsStarted")?,
        created_at,
        updated_at,
    }))
}

/// `GoalMessageSource` of a `kind: 'goal'` message source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalSource {
    pub goal_id: String,
    pub revision: i64,
    pub round: i64,
}

/// `goalSource(source)`: `Ok(None)` for another source kind.
pub fn goal_source(source: &Value) -> Result<Option<GoalSource>, String> {
    if source["kind"] != "goal" {
        return Ok(None);
    }
    let goal_id = source["goalId"].as_str().filter(|id| !id.is_empty());
    let revision = safe_integer(&source["revision"]).filter(|revision| *revision >= 1);
    let round = safe_integer(&source["round"]).filter(|round| *round >= 1);
    match (goal_id, revision, round) {
        (Some(goal_id), Some(revision), Some(round)) => Ok(Some(GoalSource {
            goal_id: goal_id.to_owned(),
            revision,
            round,
        })),
        _ => Err("goal message source is invalid".into()),
    }
}

/// `GoalFoldState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoalFoldState {
    pub goal: Option<GoalSnapshot>,
    pub rounds_started: i64,
    pub created_at: Option<i64>,
    pub updated_at: Option<i64>,
    pub last_ref: Option<GoalRef>,
    /// Insertion-ordered seen ids (`Set` iteration order).
    pub seen_goal_ids: Vec<String>,
}

fn require_same_definition(
    current: &GoalSnapshot,
    next: &GoalSnapshot,
    operation: &str,
) -> Result<(), String> {
    if next.objective != current.objective || next.max_goal_rounds != current.max_goal_rounds {
        return Err(format!(
            "goal {operation} cannot change objective or maxGoalRounds"
        ));
    }
    Ok(())
}

fn require_next_revision(current: &GoalSnapshot, next: &GoalRef, operation: &str) -> Result<(), String> {
    if next.id != current.id || next.revision != current.revision + 1 {
        return Err(format!(
            "goal {operation} must advance the current goal by one revision"
        ));
    }
    Ok(())
}

fn validate_snapshot_transition(
    state: &GoalFoldState,
    operation: &str,
    next: &GoalSnapshot,
    rounds_started: i64,
    created_at: i64,
    updated_at: i64,
    current: &GoalSnapshot,
) -> Result<(), String> {
    require_next_revision(current, &next.goal_ref(), operation)?;
    let state_updated = state.updated_at.ok_or("current goal fold lacks updatedAt")?;
    if Some(created_at) != state.created_at
        || updated_at < state_updated
        || rounds_started != state.rounds_started
    {
        return Err(format!(
            "goal {operation} does not preserve the current counters and timestamps"
        ));
    }
    match operation {
        "edit" => {
            if next.phase != current.phase || next.blocked_reason != current.blocked_reason {
                return Err("goal edit cannot change phase or blocked reason".into());
            }
        }
        "pause" => {
            require_same_definition(current, next, operation)?;
            if current.phase != "active" || next.phase != "paused" {
                return Err("goal pause has an invalid phase transition".into());
            }
        }
        "resume" => {
            require_same_definition(current, next, operation)?;
            if !["active", "paused", "blocked"].contains(&current.phase.as_str())
                || next.phase != "active"
                || state.rounds_started >= next.max_goal_rounds
            {
                return Err(
                    "goal resume has an invalid phase transition or exhausted round budget".into(),
                );
            }
        }
        "complete" => {
            require_same_definition(current, next, operation)?;
            if current.phase == "complete" || next.phase != "complete" {
                return Err("goal complete has an invalid phase transition".into());
            }
        }
        "block" => {
            require_same_definition(current, next, operation)?;
            if current.phase != "active" || next.phase != "blocked" {
                return Err("goal block has an invalid phase transition".into());
            }
        }
        "create" => {
            return Err("goal create cannot be validated as a current-goal transition".into())
        }
        _ => return Err("unknown goal snapshot operation".into()),
    }
    Ok(())
}

/// `applyGoalChange(state, change)`.
pub fn apply_goal_change(state: &mut GoalFoldState, change: &GoalChange) -> Result<(), String> {
    let goal_ref = change.goal_ref();
    match change {
        GoalChange::Clear {
            cleared,
            cleared_at,
        } => {
            let current = state.goal.as_ref().ok_or("goal clear requires a current goal")?;
            require_next_revision(current, cleared, "clear")?;
            let updated = state.updated_at.ok_or("current goal fold lacks updatedAt")?;
            if *cleared_at < updated {
                return Err("goal clear timestamp cannot precede the current goal update".into());
            }
            state.goal = None;
            state.rounds_started = 0;
            state.created_at = None;
            state.updated_at = None;
            state.last_ref = Some(goal_ref);
            Ok(())
        }
        GoalChange::Snapshot {
            operation,
            goal,
            rounds_started,
            created_at,
            updated_at,
        } => {
            if operation == "create" {
                if goal.revision != 1
                    || goal.phase != "active"
                    || *rounds_started != 0
                    || state.goal.as_ref().is_some_and(|current| current.phase != "complete")
                    || state.seen_goal_ids.contains(&goal.id)
                {
                    return Err(
                        "goal create requires a fresh active revision-one goal with zero rounds"
                            .into(),
                    );
                }
                state.seen_goal_ids.push(goal.id.clone());
            } else {
                let current = state
                    .goal
                    .clone()
                    .ok_or_else(|| format!("goal {operation} requires a current goal"))?;
                validate_snapshot_transition(
                    state,
                    operation,
                    goal,
                    *rounds_started,
                    *created_at,
                    *updated_at,
                    &current,
                )?;
            }
            state.goal = Some(goal.clone());
            state.rounds_started = *rounds_started;
            state.created_at = Some(*created_at);
            state.updated_at = Some(*updated_at);
            state.last_ref = Some(goal_ref);
            Ok(())
        }
    }
}

/// `applyGoalEvent(state, event)`.
pub fn apply_goal_event(state: &mut GoalFoldState, event: &Value) -> Result<(), String> {
    let seq = event["seq"].as_u64().unwrap_or_default();
    match event["type"].as_str().unwrap_or_default() {
        "goal/change" => {
            let change = decode_goal_change(&event["data"])?.ok_or_else(|| {
                format!("goal change at session event {seq} has an invalid kind")
            })?;
            apply_goal_change(state, &change)
        }
        "user/message" => {
            let Some(source) = goal_source(&event["data"]["source"])? else {
                return Ok(());
            };
            let valid = state.goal.as_ref().is_some_and(|current| {
                current.phase == "active"
                    && source.goal_id == current.id
                    && source.revision == current.revision
                    && source.round == state.rounds_started + 1
                    && source.round <= current.max_goal_rounds
            });
            if !valid {
                return Err(format!(
                    "goal round at session event {seq} is not the next admitted round of the active goal"
                ));
            }
            state.rounds_started = source.round;
            Ok(())
        }
        _ => Ok(()),
    }
}

/// `foldGoal(events)`.
pub fn fold_goal(events: &[Value]) -> Result<GoalFoldState, String> {
    let mut state = GoalFoldState::default();
    for event in events {
        apply_goal_event(&mut state, event)?;
    }
    Ok(state)
}

/// `GoalProjection`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalProjection {
    pub goal: GoalSnapshot,
    pub rounds_started: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// `GoalProjectionState`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoalProjectionState {
    pub current: Option<GoalProjection>,
    pub seen_goal_ids: Vec<String>,
    pub failure: Option<String>,
}

fn fold_state_of(state: &GoalProjectionState) -> GoalFoldState {
    GoalFoldState {
        goal: state.current.as_ref().map(|current| current.goal.clone()),
        rounds_started: state.current.as_ref().map_or(0, |current| current.rounds_started),
        created_at: state.current.as_ref().map(|current| current.created_at),
        updated_at: state.current.as_ref().map(|current| current.updated_at),
        last_ref: None,
        seen_goal_ids: state.seen_goal_ids.clone(),
    }
}

fn projection_state_of(state: GoalFoldState) -> Result<GoalProjectionState, String> {
    let current = match state.goal {
        None => None,
        Some(goal) => {
            let (Some(created_at), Some(updated_at)) = (state.created_at, state.updated_at) else {
                return Err("current goal fold lacks timestamps".into());
            };
            Some(GoalProjection {
                goal,
                rounds_started: state.rounds_started,
                created_at,
                updated_at,
            })
        }
    };
    Ok(GoalProjectionState {
        current,
        seen_goal_ids: state.seen_goal_ids,
        failure: None,
    })
}

/// `applyGoalProjection(state, event)`: the first invalid owned event is retained.
pub fn apply_goal_projection(state: GoalProjectionState, event: &Value) -> GoalProjectionState {
    if state.failure.is_some() {
        return state;
    }
    let owned = event["type"] == "goal/change"
        || (event["type"] == "user/message" && event["data"]["source"]["kind"] == "goal");
    if !owned {
        return state;
    }
    let mut folded = fold_state_of(&state);
    match apply_goal_event(&mut folded, event).and_then(|()| projection_state_of(folded)) {
        Ok(next) => next,
        Err(message) => GoalProjectionState {
            failure: Some(format!(
                "goal replay failed at session event {}: {message}",
                event["seq"].as_u64().unwrap_or_default()
            )),
            ..state
        },
    }
}

/// `goalProjectionDefinition`.
pub fn goal_projection_definition() -> ProjectionDefinition<GoalProjectionState> {
    ProjectionDefinition {
        key: "goal",
        init: GoalProjectionState::default,
        apply: apply_goal_projection,
    }
}

/// `GoalChanged`: the live notification after one durable goal mutation.
#[derive(Clone, Debug)]
pub struct GoalChanged {
    pub operation: String,
    pub goal_ref: GoalRef,
    pub goal: Option<GoalView>,
}

/// `goal/changed` (emit, agent-scoped).
pub struct GoalChangedEvent;
impl Event for GoalChangedEvent {
    const NAME: &'static str = "goal/changed";
    type Listener = dyn Fn(&AgentRef, &GoalChanged) + Send + Sync;
}

/// `goal/activation-changed` (emit): `{ sessionId, goal? }`.
pub struct GoalActivationChangedEvent;
impl Event for GoalActivationChangedEvent {
    const NAME: &'static str = "goal/activation-changed";
    type Listener = dyn Fn(&Value) + Send + Sync;
}

/// `pendingActivation`: one in-flight commit's activation, matched by the
/// event's identity (the serialized `goal/change` data) rather than a
/// predicted seq, so an unrelated append cannot take its place.
struct PendingActivation {
    key: String,
    activation: Activation,
    applied: bool,
}

/// The activation one commit publishes: a fixed one, or the activation in
/// force when its event applies (`edit` keeps the current one, which an
/// earlier external change may have disarmed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Activation {
    Set(&'static str),
    Keep,
}

impl Activation {
    fn resolve(self, current: &'static str) -> &'static str {
        match self {
            Self::Set(activation) => activation,
            Self::Keep => current,
        }
    }
}

struct RuntimeState {
    activation: &'static str,
    pending: Vec<PendingActivation>,
    /// Own commits whose event the committer applied before its delivery:
    /// that late delivery changes nothing.
    own_undelivered: HashSet<u64>,
    /// The seq of the latest own commit that set (not kept) the activation:
    /// an external change delivered late but logged before it is
    /// superseded by it; any other external change disarms.
    last_own_set_seq: u64,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            activation: "disarmed",
            pending: Vec::new(),
            own_undelivered: HashSet::new(),
            last_own_set_seq: 0,
        }
    }
}

/// The text of a caught panic.
fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| (*text).to_owned()))
        .unwrap_or_else(|| "panic".into())
}

/// Request input of [`GoalService::create`].
#[derive(Clone, Debug, Default)]
pub struct CreateGoalRequest {
    pub objective: String,
    pub max_goal_rounds: Option<f64>,
}

/// Request input of [`GoalService::edit`].
#[derive(Clone, Debug, Default)]
pub struct EditGoalRequest {
    pub objective: Option<String>,
    pub max_goal_rounds: Option<f64>,
}

fn resolve_max_goal_rounds(value: f64) -> Result<i64, HarnessError> {
    safe_integer(&json!(value))
        .filter(|rounds| *rounds >= 1)
        .ok_or_else(|| {
            goal_error(
                "maxGoalRounds must be a positive safe integer",
                "GOAL_INVALID_MAX_ROUNDS",
            )
        })
}

fn resolve_objective(value: &str) -> Result<String, HarnessError> {
    let trimmed = js_trim(value);
    if trimmed.is_empty() {
        return Err(goal_error(
            "goal objective must be a non-empty string",
            "GOAL_INVALID_OBJECTIVE",
        ));
    }
    Ok(trimmed.to_owned())
}

fn resolve_block_reason(reason: &Value) -> Result<BlockReason, HarnessError> {
    let code = reason.get("code").and_then(Value::as_str);
    let message = reason.get("message").and_then(Value::as_str);
    match (code, message) {
        (Some(code), Some(message)) if KEBAB.is_match(code) && !js_trim(message).is_empty() => {
            Ok(BlockReason {
                code: code.to_owned(),
                message: js_trim(message).to_owned(),
            })
        }
        _ => Err(goal_error(
            "goal block reason requires a lower-kebab-case code and a non-empty message",
            "GOAL_INVALID_BLOCK_REASON",
        )),
    }
}

/// `ctx.goals`.
pub struct GoalService {
    ctx: Context,
    default_max_goal_rounds: i64,
    runtime: Mutex<HashMap<String, RuntimeState>>,
    projection: ProjectionHandle<GoalProjectionState>,
    /// One dispatcher per agent: every mutation, activation change and
    /// `goal/changed` delivery runs on it.
    dispatch: Dispatchers,
}

impl GoalService {
    fn assert_live(&self, agent: &AgentRef) -> Result<(), HarnessError> {
        if !is_live(agent) {
            return Err(goal_error(
                format!("agent \"{}\" is not live in this registry", agent.id()),
                "GOAL_AGENT_NOT_LIVE",
            ));
        }
        Ok(())
    }

    fn projection_state(&self, agent: &AgentRef) -> Result<GoalProjectionState, HarnessError> {
        let session = session_of(agent).map_err(|error| goal_error(error, "GOAL_AGENT_NOT_LIVE"))?;
        self.projection
            .state_of(&*session)
            .map_err(|error| goal_error(error, "GOAL_STATE_CORRUPT"))
    }

    fn state(&self, agent: &AgentRef) -> Result<Option<GoalProjection>, HarnessError> {
        let state = self.projection_state(agent)?;
        if let Some(failure) = state.failure {
            return Err(goal_error(failure, "GOAL_STATE_CORRUPT"));
        }
        Ok(state.current)
    }

    fn activation(&self, agent: &AgentRef) -> &'static str {
        self.runtime
            .lock()
            .unwrap()
            .get(&agent.id())
            .map_or("disarmed", |runtime| runtime.activation)
    }

    fn view(&self, state: Option<GoalProjection>, activation: &'static str) -> Option<GoalView> {
        state.map(|state| GoalView {
            goal: state.goal,
            rounds_started: state.rounds_started,
            created_at: state.created_at,
            updated_at: state.updated_at,
            activation,
        })
    }

    /// Publish one process-local activation edge when it actually changes.
    /// Runs on the agent's dispatcher.
    fn set_activation(&self, agent: &AgentRef, activation: &'static str) {
        let changed = {
            let mut runtime = self.runtime.lock().unwrap();
            Self::store_activation(runtime.entry(agent.id()).or_default(), activation)
        };
        if changed {
            self.emit_activation(agent, activation);
        }
    }

    fn store_activation(runtime: &mut RuntimeState, activation: &'static str) -> bool {
        if runtime.activation == activation {
            return false;
        }
        runtime.activation = activation;
        true
    }

    fn emit_activation(&self, agent: &AgentRef, activation: &'static str) {
        let Ok(state) = self.projection_state(agent) else {
            return;
        };
        if state.failure.is_some() {
            return;
        }
        let mut payload = json!({"sessionId": agent.id()});
        if let Some(goal) = self.view(state.current, activation) {
            payload["goal"] = json!({
                "id": goal.goal.id,
                "revision": goal.goal.revision,
                "activation": goal.activation,
            });
        }
        // Listeners may start and join work that mutates this agent.
        let _lend = self.dispatch.lend(&agent.id());
        for listener in self.ctx.listeners::<GoalActivationChangedEvent>() {
            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| listener(&payload))) {
                self.ctx.warn(format!(
                    "event \"goal/activation-changed\" listener threw: {}",
                    panic_text(&*panic)
                ));
            }
        }
    }

    /// The `session/event` listener for one `goal/change`, on the agent's
    /// dispatcher, in delivery (session) order: the in-flight commit's own
    /// event applies its pending activation once; an own event the committer
    /// already applied changes nothing; an external change disarms, unless a
    /// later own commit already set the activation (index.ts:262).
    fn apply_goal_change_event(&self, agent: &AgentRef, event: &Value) {
        let key = event["data"].to_string();
        let seq = event["seq"].as_u64().unwrap_or(u64::MAX);
        let changed = {
            let mut runtime = self.runtime.lock().unwrap();
            let runtime = runtime.entry(agent.id()).or_default();
            let current = runtime.activation;
            let activation = match runtime.pending.iter_mut().find(|pending| pending.key == key) {
                Some(pending) if pending.applied => None,
                Some(pending) => {
                    pending.applied = true;
                    Some(pending.activation.resolve(current))
                }
                None if runtime.own_undelivered.remove(&seq) => None,
                None if seq < runtime.last_own_set_seq => None,
                None => Some("disarmed"),
            };
            activation.filter(|activation| Self::store_activation(runtime, activation))
        };
        if let Some(activation) = changed {
            self.emit_activation(agent, activation);
        }
    }

    /// Enter the agent's dispatcher, apply the events other threads left
    /// for it (so `f` reads current activation), run `f`, then drain again.
    /// A `mutation` that would re-enter a publishing `goal/change` fails as
    /// the pinned nested append does (session index.ts:659).
    fn on_dispatcher<T>(
        &self,
        agent: &AgentRef,
        mutation: bool,
        f: impl FnOnce() -> T,
    ) -> Result<T, HarnessError> {
        let turn = self
            .dispatch
            .acquire(&agent.id(), mutation)
            .map_err(|_| HarnessError::new("Error", REENTRANT_APPEND, ""))?;
        turn.drain(|event| self.apply_goal_change_event(agent, event));
        let value = f();
        turn.finish(|event| self.apply_goal_change_event(agent, event));
        Ok(value)
    }

    /// Deliver one `goal/changed` to every agent-scoped observer; a failing
    /// observer is reported and the rest still run (dispatch.ts:127).
    fn notify(&self, agent: &AgentRef, notification: &GoalChanged) {
        // Observers may start and join work that mutates this agent.
        let _lend = self.dispatch.lend(&agent.id());
        for listener in self.ctx.listeners_for::<GoalChangedEvent>(&agent.id()) {
            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| listener(agent, notification))) {
                self.ctx.warn(format!(
                    "agent event \"goal/changed\" listener threw: {}",
                    panic_text(&*panic)
                ));
            }
        }
    }

    /// `get(agent)`.
    pub fn get(&self, agent: &AgentRef) -> Result<Option<GoalView>, HarnessError> {
        self.assert_live(agent)?;
        let state = self.state(agent)?;
        Ok(self.view(state, self.activation(agent)))
    }

    /// `disarm(agent)`.
    pub fn disarm(&self, agent: &AgentRef) -> Result<Option<GoalView>, HarnessError> {
        self.assert_live(agent)?;
        self.on_dispatcher(agent, false, || self.set_activation(agent, "disarmed"))?;
        let state = self.state(agent)?;
        Ok(self.view(state, self.activation(agent)))
    }

    fn prepare(&self, agent: &AgentRef) -> Result<Option<GoalProjection>, HarnessError> {
        self.assert_live(agent)?;
        self.state(agent)
    }

/// `expectCurrent` failing for a ref whose revision is not an integer.
    fn stale_ref_message(&self, agent: &AgentRef, id: &str, revision: f64) -> String {
        match self.prepare(agent) {
            Err(error) => error.message,
            Ok(None) => "no current goal".into(),
            Ok(Some(state)) => format!(
                "stale goal ref \"{id}\" revision {}; current is \"{}\" revision {}",
                super::repeat_tool_reminder::js_number_string(revision),
                state.goal.id,
                state.goal.revision
            ),
        }
    }

    fn expect_current(
        state: Option<GoalProjection>,
        goal_ref: &GoalRef,
    ) -> Result<GoalProjection, HarnessError> {
        let state = state.ok_or_else(|| goal_error("no current goal", "GOAL_NOT_FOUND"))?;
        let current = &state.goal;
        if goal_ref.id != current.id || goal_ref.revision != current.revision {
            return Err(goal_error(
                format!(
                    "stale goal ref \"{}\" revision {}; current is \"{}\" revision {}",
                    goal_ref.id, goal_ref.revision, current.id, current.revision
                ),
                "GOAL_STALE_REVISION",
            ));
        }
        Ok(state)
    }

    fn transition_error(current: &GoalSnapshot, operation: &str, allowed: &[&str]) -> HarnessError {
        goal_error(
            format!(
                "cannot {operation} goal \"{}\" from phase \"{}\"; expected {}",
                current.id,
                current.phase,
                allowed.join(" or ")
            ),
            "GOAL_INVALID_TRANSITION",
        )
    }

    fn with_phase(current: &GoalSnapshot, phase: &str) -> GoalSnapshot {
        GoalSnapshot {
            id: current.id.clone(),
            revision: current.revision + 1,
            objective: current.objective.clone(),
            phase: phase.to_owned(),
            blocked_reason: None,
            max_goal_rounds: current.max_goal_rounds,
        }
    }

    fn next_mutation_time(state: &GoalProjection) -> i64 {
        super::super::now_ms().max(state.updated_at)
    }

    /// `create(agent, request)`.
    pub fn create(&self, agent: &AgentRef, request: &CreateGoalRequest) -> Result<GoalView, HarnessError> {
        self.mutate(agent, || self.create_locked(agent, request))
    }

    fn create_locked(
        &self,
        agent: &AgentRef,
        request: &CreateGoalRequest,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        let objective = resolve_objective(&request.objective)?;
        let max_goal_rounds = resolve_max_goal_rounds(
            request
                .max_goal_rounds
                .unwrap_or(self.default_max_goal_rounds as f64),
        )?;
        let state = self.prepare(agent)?;
        if let Some(current) = state.as_ref().map(|state| &state.goal) {
            if current.phase != "complete" {
                return Err(goal_error(
                    format!(
                        "goal \"{}\" already exists with phase \"{}\"",
                        current.id, current.phase
                    ),
                    "GOAL_ALREADY_EXISTS",
                ));
            }
        }
        let now = super::super::now_ms();
        let goal = GoalSnapshot {
            id: format!("goal-{}", super::super::new_id()),
            revision: 1,
            objective,
            phase: "active".into(),
            blocked_reason: None,
            max_goal_rounds,
        };
        self.commit_snapshot(agent, "create", goal, 0, now, now, Activation::Set("armed"))
    }

    /// `edit(agent, ref, request)`.
    pub fn edit(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
        request: &EditGoalRequest,
    ) -> Result<GoalView, HarnessError> {
        self.mutate(agent, || self.edit_locked(agent, goal_ref, request))
    }

    fn edit_locked(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
        request: &EditGoalRequest,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        let state = Self::expect_current(self.prepare(agent)?, goal_ref)?;
        if request.objective.is_none() && request.max_goal_rounds.is_none() {
            return Err(goal_error(
                "goal edit requires objective and/or maxGoalRounds",
                "GOAL_INVALID_EDIT",
            ));
        }
        let mut goal = state.goal.clone();
        goal.revision += 1;
        if let Some(objective) = &request.objective {
            goal.objective = resolve_objective(objective)?;
        }
        if let Some(rounds) = request.max_goal_rounds {
            goal.max_goal_rounds = resolve_max_goal_rounds(rounds)?;
        }
        self.commit_current(agent, &state, "edit", goal, Activation::Keep)
    }

    fn transition(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
        operation: &str,
        allowed: &[&str],
        phase: &str,
        activation: &'static str,
    ) -> Result<GoalView, HarnessError> {
        self.mutate(agent, || {
            let state = Self::expect_current(self.prepare(agent)?, goal_ref)?;
            if !allowed.contains(&state.goal.phase.as_str()) {
                return Err(Self::transition_error(&state.goal, operation, allowed));
            }
            let goal = Self::with_phase(&state.goal, phase);
            self.commit_current(agent, &state, operation, goal, Activation::Set(activation))
        })
    }

    /// `pause(agent, ref)`.
    pub fn pause(&self, agent: &AgentRef, goal_ref: &GoalRef) -> Result<GoalView, HarnessError> {
        self.transition(agent, goal_ref, "pause", &["active"], "paused", "disarmed")
    }

    /// `resume(agent, ref)`.
    pub fn resume(&self, agent: &AgentRef, goal_ref: &GoalRef) -> Result<GoalView, HarnessError> {
        self.mutate(agent, || self.resume_locked(agent, goal_ref))
    }

    fn resume_locked(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        let state = Self::expect_current(self.prepare(agent)?, goal_ref)?;
        let current = &state.goal;
        let resumable = ["active", "paused", "blocked"];
        if !resumable.contains(&current.phase.as_str()) {
            return Err(Self::transition_error(current, "resume", &resumable));
        }
        if current.phase == "active" && self.activation(agent) == "armed" {
            return Err(goal_error(
                format!("goal \"{}\" is already active and armed", current.id),
                "GOAL_INVALID_TRANSITION",
            ));
        }
        if state.rounds_started >= current.max_goal_rounds {
            return Err(goal_error(
                format!(
                    "goal \"{}\" exhausted {} goal rounds; increase maxGoalRounds before resuming",
                    current.id, current.max_goal_rounds
                ),
                "GOAL_INVALID_TRANSITION",
            ));
        }
        let goal = Self::with_phase(current, "active");
        self.commit_current(agent, &state, "resume", goal, Activation::Set("armed"))
    }

    /// `complete(agent, ref)`.
    pub fn complete(&self, agent: &AgentRef, goal_ref: &GoalRef) -> Result<GoalView, HarnessError> {
        self.transition(
            agent,
            goal_ref,
            "complete",
            &["active", "paused", "blocked"],
            "complete",
            "disarmed",
        )
    }

    /// `block(agent, ref, reason)`; `reason` is `{ code, message }`.
    pub fn block(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
        reason: &Value,
    ) -> Result<GoalView, HarnessError> {
        self.mutate(agent, || self.block_locked(agent, goal_ref, reason))
    }

    fn block_locked(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
        reason: &Value,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        let state = Self::expect_current(self.prepare(agent)?, goal_ref)?;
        if state.goal.phase != "active" {
            return Err(Self::transition_error(&state.goal, "block", &["active"]));
        }
        let mut goal = Self::with_phase(&state.goal, "blocked");
        goal.blocked_reason = Some(resolve_block_reason(reason)?);
        self.commit_current(agent, &state, "block", goal, Activation::Set("disarmed"))
    }

    /// `clear(agent, ref)`: returns the tombstone ref.
    pub fn clear(&self, agent: &AgentRef, goal_ref: &GoalRef) -> Result<GoalRef, HarnessError> {
        self.mutate(agent, || self.clear_locked(agent, goal_ref))
    }

    fn clear_locked(
        &self,
        agent: &AgentRef,
        goal_ref: &GoalRef,
    ) -> Result<(GoalRef, GoalChanged), HarnessError> {
        let state = Self::expect_current(self.prepare(agent)?, goal_ref)?;
        let tombstone = GoalRef {
            id: state.goal.id.clone(),
            revision: state.goal.revision + 1,
        };
        let change = GoalChange::Clear {
            cleared: tombstone.clone(),
            cleared_at: Self::next_mutation_time(&state),
        };
        let notification = self.commit(agent, &change, Activation::Set("disarmed"))?;
        Ok((tombstone, notification))
    }

    fn commit_current(
        &self,
        agent: &AgentRef,
        state: &GoalProjection,
        operation: &str,
        goal: GoalSnapshot,
        activation: Activation,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        self.commit_snapshot(
            agent,
            operation,
            goal,
            state.rounds_started,
            state.created_at,
            Self::next_mutation_time(state),
            activation,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_snapshot(
        &self,
        agent: &AgentRef,
        operation: &str,
        goal: GoalSnapshot,
        rounds_started: i64,
        created_at: i64,
        updated_at: i64,
        activation: Activation,
    ) -> Result<(GoalView, GoalChanged), HarnessError> {
        let change = GoalChange::Snapshot {
            operation: operation.to_owned(),
            goal: goal.clone(),
            rounds_started,
            created_at,
            updated_at,
        };
        let notification = self.commit(agent, &change, activation)?;
        let view = GoalView {
            goal,
            rounds_started,
            created_at,
            updated_at,
            activation: self.activation(agent),
        };
        Ok((view, notification))
    }

    /// Commit one mutation into the goal log and live event stream, then
    /// notify `goal/changed` observers before returning (index.ts:609).
    fn commit(
        &self,
        agent: &AgentRef,
        change: &GoalChange,
        activation: Activation,
    ) -> Result<GoalChanged, HarnessError> {
        let goal_ref = change.goal_ref();
        let session = session_of(agent).map_err(|error| goal_error(error, "GOAL_AGENT_NOT_LIVE"))?;
        let data = change.to_json();
        let key = data.to_string();
        self.runtime
            .lock()
            .unwrap()
            .entry(agent.id())
            .or_default()
            .pending
            .push(PendingActivation { key: key.clone(), activation, applied: false });
        let appended = {
            let _publishing = self.dispatch.publishing(&agent.id());
            session.append("goal/change", data, None, SurfaceOp::None)
        };
        let undelivered = {
            let mut runtime = self.runtime.lock().unwrap();
            let runtime = runtime.get_mut(&agent.id()).expect("runtime state of a committing agent");
            let position = runtime.pending.iter().rposition(|pending| pending.key == key);
            let pending = position.map(|position| runtime.pending.remove(position));
            match &appended {
                Err(_) => false,
                Ok(seq) => {
                    if let Activation::Set(_) = activation {
                        runtime.last_own_set_seq = runtime.last_own_set_seq.max(*seq);
                    }
                    if pending.is_some_and(|pending| pending.applied) {
                        // Its listener published the edge; the original
                        // still reassigns without an event (index.ts:615).
                        runtime.activation = activation.resolve(runtime.activation);
                        false
                    } else {
                        // Another thread is delivering it: apply it here.
                        runtime.own_undelivered.insert(*seq);
                        true
                    }
                }
            }
        };
        appended.map_err(|error| HarnessError::new("Error", error, ""))?;
        if undelivered {
            // The events that delivery already left for this dispatcher
            // precede ours; then ours, published as its delivery would be:
            // a mutation from its activation listeners re-enters.
            let _publishing = self.dispatch.publishing(&agent.id());
            if let Ok(turn) = self.dispatch.acquire(&agent.id(), false) {
                turn.drain(|event| self.apply_goal_change_event(agent, event));
                turn.finish(|event| self.apply_goal_change_event(agent, event));
            }
            let changed = {
                let mut runtime = self.runtime.lock().unwrap();
                let runtime = runtime.entry(agent.id()).or_default();
                let target = activation.resolve(runtime.activation);
                Self::store_activation(runtime, target).then_some(target)
            };
            if let Some(target) = changed {
                self.emit_activation(agent, target);
            }
        }
        let goal = self.view(self.state(agent)?, self.activation(agent));
        let notification = GoalChanged {
            operation: change.operation().to_owned(),
            goal_ref,
            goal,
        };
        self.notify(agent, &notification);
        Ok(notification)
    }

    /// Run one mutation on the agent's dispatcher: check, durable append,
    /// activation and observers as one call stack; a mutation from an
    /// observer on this thread nests depth-first.
    ///
    /// A mutation while this thread publishes the agent's `session/event`
    /// fails as the pinned Session's nested append does (session
    /// index.ts:659).
    fn mutate<T>(
        &self,
        agent: &AgentRef,
        mutation: impl FnOnce() -> Result<(T, GoalChanged), HarnessError>,
    ) -> Result<T, HarnessError> {
        if publishing(agent) {
            return Err(HarnessError::new("Error", REENTRANT_APPEND, ""));
        }
        self.on_dispatcher(agent, true, mutation)?.map(|(value, _)| value)
    }
}

/// The `@Remote` surface of `GoalService` (index.ts:279-646): `get`,
/// `create` (the `remoteExportCreate` result `{ ref }`), `edit`, `pause`,
/// `resume`, `complete` and `clear`. A thrown `GoalError` crosses as its
/// message (typed remote errors are host-dependent).
struct GoalsBridge(Arc<GoalService>);

fn remote_number(value: &Value) -> Option<f64> {
    match value {
        Value::Null => None,
        value => Some(value.as_f64().unwrap_or(f64::NAN)),
    }
}

/// A wire goal ref. A revision that is not an integer can never equal the
/// current one, so it fails as the original's exact comparison does.
fn remote_ref(goals: &GoalService, agent: &AgentRef, value: Option<&Value>) -> Result<GoalRef, String> {
    let value = value.ok_or("expected a goal ref argument")?;
    let id = value["id"].as_str().ok_or("expected a goal ref argument")?.to_owned();
    let revision = value["revision"].as_f64().ok_or("expected a goal ref argument")?;
    match safe_integer(&value["revision"]) {
        Some(revision) => Ok(GoalRef { id, revision }),
        None => Err(goals.stale_ref_message(agent, &id, revision)),
    }
}

impl ServiceBridge for GoalsBridge {
    fn call(
        &self,
        caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> crate::plugin_host::BoxFuture<'static, Result<Value, String>> {
        let goals = self.0.clone();
        Box::pin(async move {
            let agent = crate::plugins::agent_loop::agent_arg(&caller, args.first())?;
            let view = |view: Option<GoalView>| view.map_or(Value::Null, |view| view.to_json());
            let fail = |error: HarnessError| error.message;
            match method.as_str() {
                "get" => goals.get(&agent).map(view).map_err(fail),
                "create" => {
                    let request = args.get(1).cloned().unwrap_or(Value::Null);
                    let request = CreateGoalRequest {
                        objective: request["objective"].as_str().unwrap_or_default().to_owned(),
                        max_goal_rounds: remote_number(&request["maxGoalRounds"]),
                    };
                    let created = goals.create(&agent, &request).map_err(fail)?;
                    Ok(json!({"ref": created.goal.goal_ref().to_json()}))
                }
                "edit" => {
                    let goal_ref = remote_ref(&goals, &agent, args.get(1))?;
                    let request = args.get(2).cloned().unwrap_or(Value::Null);
                    let request = EditGoalRequest {
                        objective: request
                            .get("objective")
                            .filter(|value| !value.is_null())
                            .map(|value| value.as_str().unwrap_or_default().to_owned()),
                        max_goal_rounds: remote_number(&request["maxGoalRounds"]),
                    };
                    goals.edit(&agent, &goal_ref, &request).map(|v| v.to_json()).map_err(fail)
                }
                "pause" | "resume" | "complete" => {
                    let goal_ref = remote_ref(&goals, &agent, args.get(1))?;
                    let result = match method.as_str() {
                        "pause" => goals.pause(&agent, &goal_ref),
                        "resume" => goals.resume(&agent, &goal_ref),
                        _ => goals.complete(&agent, &goal_ref),
                    };
                    result.map(|v| v.to_json()).map_err(fail)
                }
                "clear" => {
                    let goal_ref = remote_ref(&goals, &agent, args.get(1))?;
                    goals.clear(&agent, &goal_ref).map(|r| r.to_json()).map_err(fail)
                }
                other => Err(format!("goals.{other}() is not available to JavaScript plugins")),
            }
        })
    }
}

struct GoalPlugin;

impl Plugin for GoalPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-goal"
    }
    fn inject(&self) -> Inject {
        // The original also injects `sessionProjections` (interim_host seam).
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let default = config
            .get("defaultMaxGoalRounds")
            .cloned()
            .unwrap_or(json!(256));
        let default_max_goal_rounds = default
            .as_f64()
            .ok_or("defaultMaxGoalRounds must be a number")
            .and_then(|value| resolve_max_goal_rounds(value).map_err(|_| "maxGoalRounds must be a positive safe integer"))?;
        let service = Arc::new(GoalService {
            ctx: ctx.clone(),
            default_max_goal_rounds,
            runtime: Mutex::default(),
            projection: SessionProjections::register(goal_projection_definition()),
            dispatch: Dispatchers::default(),
        });
        ctx.provide("goals", service.clone(), Some(Arc::new(GoalsBridge(service.clone()))))?;
        let created = Arc::downgrade(&service);
        ctx.on::<AgentCreated>(Arc::new(move |agent: AgentRef| {
            if let Some(service) = created.upgrade() {
                let _ = service.on_dispatcher(&agent, false, || service.set_activation(&agent, "disarmed"));
            }
            Box::pin(async { Ok(()) })
        }))?;
        let events = Arc::downgrade(&service);
        on_session_event(ctx, move |agent: &AgentRef, event: &Value| {
            if event["type"] != "goal/change" {
                return;
            }
            let Some(service) = events.upgrade() else {
                return;
            };
            // Never waits: left in the inbox when another thread owns the
            // agent's dispatcher, whose owner applies it before releasing.
            let offered = service.dispatch.offer(&agent.id(), event);
            if let Some(turn) = offered {
                // Events other threads left for this holder precede it.
                turn.drain(|event| service.apply_goal_change_event(agent, event));
                service.apply_goal_change_event(agent, event);
                turn.finish(|event| service.apply_goal_change_event(agent, event));
            };
        })?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-goal").then(|| Arc::new(GoalPlugin) as Arc<dyn Plugin>)
}
