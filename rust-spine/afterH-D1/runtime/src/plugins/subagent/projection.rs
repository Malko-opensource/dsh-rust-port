//! Pure Session projections for subagent identity (mode/label) and
//! active-turn duration (packages/subagent/subagent/src/projection.ts and
//! projection-types.ts).
use super::descriptor::{parse_subagent_descriptor, Descriptor};
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{json, Map, Value};

/// Fold state for a subagent's latest timing snapshot (`TimingState`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimingState {
    pub settled_ms: i64,
    /// `(since, through)` of the open turn.
    pub active: Option<(i64, i64)>,
    pub pending_turn_start: Option<i64>,
    pub descriptor_seen: bool,
    pub last_turn_completed: Option<bool>,
}

impl TimingState {
    /// The wire view (`SubagentTimingProjection`).
    pub fn view(&self) -> Value {
        let mut map = Map::new();
        map.insert("settledMs".into(), self.settled_ms.into());
        if let Some((since, through)) = self.active {
            map.insert("active".into(), json!({ "since": since, "through": through }));
        }
        if let Some(completed) = self.last_turn_completed {
            map.insert("lastTurnCompleted".into(), completed.into());
        }
        Value::Object(map)
    }
}

fn time(event: &Value) -> i64 {
    event["time"].as_f64().unwrap_or(0.0) as i64
}

/// `subagentTimingProjectionDefinition`: turn boundaries folded around the
/// child's own durable descriptor; every descriptor resets the state.
pub struct SubagentTimingProjection;

impl ProjectionDefinition for SubagentTimingProjection {
    type State = TimingState;
    fn key(&self) -> &'static str {
        "subagentTiming"
    }
    fn state_version(&self) -> u32 {
        3
    }
    fn init(&self, _header: &Value, _inherited: u64) -> TimingState {
        TimingState::default()
    }
    fn apply(&self, state: &mut TimingState, event: &Value) {
        match event["type"].as_str() {
            Some("turn/start") => {
                state.last_turn_completed = None;
                if state.descriptor_seen {
                    state.active = Some((time(event), time(event)));
                } else {
                    state.pending_turn_start = Some(time(event));
                }
            }
            Some("subagent/descriptor") => {
                let since = state.active.map(|(since, _)| since).or(state.pending_turn_start);
                *state = TimingState {
                    descriptor_seen: true,
                    settled_ms: 0,
                    active: since.map(|since| (since, time(event))),
                    ..TimingState::default()
                };
            }
            Some("turn/end") => {
                if !state.descriptor_seen {
                    state.pending_turn_start = None;
                    return;
                }
                let Some((since, _)) = state.active.take() else { return };
                state.settled_ms += (time(event) - since).max(0);
                state.last_turn_completed = Some(event["data"]["reason"]["kind"] == "completed");
            }
            _ => {
                if let Some((_, through)) = state.active.as_mut() {
                    *through = time(event);
                }
            }
        }
    }
}

/// Durable identity of one descriptor-backed subagent session
/// (`SubagentIdentityProjection`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// `true` for a continuable child, `false` for one-shot.
    pub continuable: bool,
    pub label: Option<String>,
    /// Seq of the folded `subagent/descriptor` event.
    pub seq: u64,
}

impl Identity {
    pub fn view(&self) -> Value {
        let mut map = Map::new();
        map.insert(
            "mode".into(),
            if self.continuable { "continuable" } else { "one-shot" }.into(),
        );
        if let Some(label) = &self.label {
            map.insert("label".into(), label.clone().into());
        }
        map.insert("seq".into(), self.seq.into());
        Value::Object(map)
    }
}

/// `IdentityState`: the identity from the last valid descriptor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdentityState {
    pub identity: Option<Identity>,
}

impl IdentityState {
    /// The wire view: the identity, or `null` without a valid descriptor.
    pub fn view(&self) -> Value {
        self.identity.as_ref().map_or(Value::Null, Identity::view)
    }
}

/// Interpret one `subagent/descriptor` event; no value when it cannot be trusted.
fn descriptor_identity(event: &Value) -> Option<Identity> {
    let seq = event["seq"].as_u64().unwrap_or(0);
    match parse_subagent_descriptor(&event["data"]).ok().flatten()? {
        Descriptor::OneShot { label, .. } => Some(Identity {
            continuable: false,
            label,
            seq,
        }),
        Descriptor::Continuable(d) => Some(Identity {
            continuable: true,
            label: Some(d.label),
            seq,
        }),
    }
}

/// `subagentIdentityProjectionDefinition`: last-wins over descriptor events;
/// an invalid one resets to no identity.
pub struct SubagentIdentityProjection;

impl ProjectionDefinition for SubagentIdentityProjection {
    type State = IdentityState;
    fn key(&self) -> &'static str {
        "subagent"
    }
    fn state_version(&self) -> u32 {
        2
    }
    fn init(&self, _header: &Value, _inherited: u64) -> IdentityState {
        IdentityState::default()
    }
    fn apply(&self, state: &mut IdentityState, event: &Value) {
        if event["type"] == "subagent/descriptor" {
            state.identity = descriptor_identity(event);
        }
    }
}
