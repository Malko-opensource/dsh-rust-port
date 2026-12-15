//! Hand-written projection units beside the generated ones.
//!
//! A native unit is a spine [`ProjectionDefinition`] wrapped in [`NativeUnit`],
//! which adds what the client-facing registry needs and the definition does
//! not carry: the owning package, summary membership, the wire view, the
//! cached-checkpoint reader, and change detection. The registry drives it
//! through the object-safe [`Unit`] face.
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{value::RawValue, Value};
use std::any::Any;

type Raw = Box<RawValue>;
/// A native unit's state between events.
pub type State = Box<dyn Any + Send + Sync>;

/// Object-safe face of a native unit, as the registry drives it.
pub trait Unit: Send + Sync {
    fn key(&self) -> &'static str;
    fn owner(&self) -> &'static str;
    fn version(&self) -> u64;
    fn summary(&self) -> bool;
    fn init(&self, header: &Value, inherited_event_count: u64) -> State;
    /// Fold one event; `Ok(true)` when the wire view changed (the original's
    /// `Object.is` on the raw view result).
    fn apply(&self, state: &mut State, event: &Value) -> Result<bool, String>;
    /// Whether events of this type reach [`Unit::apply`]; other events leave
    /// the state and view unchanged and are never decoded for the unit.
    fn reads(&self, event_type: &str) -> bool;
    fn view(&self, state: &State) -> Result<Raw, String>;
    /// The wire view of a persisted checkpoint value, or `None` when it is not this unit's state.
    fn read(&self, cached: &RawValue) -> Option<Raw>;
}

/// The registry adapter over one spine definition.
pub struct NativeUnit<P: ProjectionDefinition> {
    pub definition: P,
    /// The package whose mount enables the unit (`ProjectionRegistry::configured`).
    pub owner: &'static str,
    /// Whether a Session summary carries the unit (`wire.summary`, default `true`).
    pub summary: bool,
    /// `wire.view`.
    pub view: fn(&P::State) -> Value,
    /// Whether the raw view result changed by reference across one event.
    pub view_changed: fn(before: &P::State, after: &P::State, event: &Value) -> bool,
    /// A fold failure the definition recorded in its state (the original `apply` throws).
    /// The spine's `ProjectionDefinition::apply` cannot fail; this state-carried
    /// failure stands in until integrator ask 25 (`apply -> Result`) lands.
    pub failure: fn(&P::State) -> Option<String>,
    /// The view of a persisted checkpoint state value.
    pub cached_view: fn(&Value) -> Option<Value>,
    /// The event types the definition folds; it ignores every other one.
    pub reads: fn(&str) -> bool,
}

impl<P: ProjectionDefinition> Unit for NativeUnit<P> {
    fn key(&self) -> &'static str {
        self.definition.key()
    }
    fn owner(&self) -> &'static str {
        self.owner
    }
    fn version(&self) -> u64 {
        self.definition.state_version() as u64
    }
    fn summary(&self) -> bool {
        self.summary
    }
    fn init(&self, header: &Value, inherited_event_count: u64) -> State {
        Box::new(self.definition.init(header, inherited_event_count))
    }
    fn apply(&self, state: &mut State, event: &Value) -> Result<bool, String> {
        let state = state.downcast_mut::<P::State>().ok_or("native projection state type")?;
        let before = state.clone();
        self.definition.apply(state, event);
        if let Some(failure) = (self.failure)(state) {
            return Err(failure);
        }
        Ok((self.view_changed)(&before, state, event))
    }
    fn reads(&self, event_type: &str) -> bool {
        (self.reads)(event_type)
    }
    fn view(&self, state: &State) -> Result<Raw, String> {
        let state = state.downcast_ref::<P::State>().ok_or("native projection state type")?;
        serde_json::value::to_raw_value(&(self.view)(state)).map_err(|e| e.to_string())
    }
    fn read(&self, cached: &RawValue) -> Option<Raw> {
        let value: Value = serde_json::from_str(cached.get()).ok()?;
        serde_json::value::to_raw_value(&(self.cached_view)(&value)?).ok()
    }
}

/// `@deepseek-ai/dsh-agent-loop` `inboxProjectionDefinition` (stateVersion 3).
pub mod inbox {
    use super::*;
    use crate::session_inbox::{Inbox, InboxTarget};

    /// The inbox fold plus the first splice failure, which the original throws.
    #[derive(Clone, Default)]
    pub struct InboxState {
        pub inbox: Inbox,
        pub failure: Option<String>,
    }

    pub struct InboxDefinition;

    impl ProjectionDefinition for InboxDefinition {
        type State = InboxState;
        fn key(&self) -> &'static str {
            "inbox"
        }
        fn state_version(&self) -> u32 {
            3
        }
        fn init(&self, _header: &Value, _inherited_event_count: u64) -> InboxState {
            InboxState::default()
        }
        fn apply(&self, state: &mut InboxState, event: &Value) {
            if state.failure.is_some() {
                return;
            }
            let name = event["type"].as_str().unwrap_or_default();
            if !matches!(name, "agent/inbox/spliced" | "step/start" | "turn/end" | "session/end-seed") {
                return;
            }
            let seq = event["seq"].as_u64().unwrap_or_default() as usize;
            let fields = serde_json::from_str::<crate::session_history::Fields>(&event.to_string()).map_err(|e| e.to_string());
            if let Err(error) = fields.and_then(|fields| state.inbox.apply(name, &fields, seq)) {
                state.failure = Some(error);
            }
        }
    }

    fn queues(inbox: &Inbox) -> Value {
        let list = |target| serde_json::to_value(inbox.queue(target)).unwrap_or(Value::Array(Vec::new()));
        serde_json::json!({ "next-turn": list(InboxTarget::NextTurn), "next-step": list(InboxTarget::NextStep) })
    }

    pub fn unit() -> NativeUnit<InboxDefinition> {
        NativeUnit {
            definition: InboxDefinition,
            owner: "@deepseek-ai/dsh-agent-loop",
            summary: true,
            view: |state| queues(&state.inbox),
            // Every splice builds a new queues object; claim-only changes keep it.
            view_changed: |_, after, event| after.failure.is_none() && event["type"] == "agent/inbox/spliced",
            reads: |name| matches!(name, "agent/inbox/spliced" | "step/start" | "turn/end" | "session/end-seed"),
            failure: |state| state.failure.clone(),
            // `inboxStateSchema`: `{queues: {next-turn, next-step}, claim:
            // {pending, interrupted}}`, each a list of messages with a string
            // `id`; extra keys are stripped, anything else omits the unit.
            cached_view: |value| {
                fn messages(list: Option<&Value>) -> Option<()> {
                    list?.as_array()?.iter().all(|message| message.get("id").is_some_and(Value::is_string)).then_some(())
                }
                let queues = value.as_object()?.get("queues")?.as_object()?;
                let claim = value.get("claim")?.as_object()?;
                messages(queues.get("next-turn"))?;
                messages(queues.get("next-step"))?;
                messages(claim.get("pending"))?;
                messages(claim.get("interrupted"))?;
                Some(serde_json::json!({"next-turn": queues["next-turn"], "next-step": queues["next-step"]}))
            },
        }
    }
}

/// Native units in registration order after the generated ones.
pub fn units() -> Vec<std::sync::Arc<dyn Unit>> {
    vec![std::sync::Arc::new(inbox::unit())]
}

/// `@deepseek-ai/dsh-subagent` `subagentIdentityProjectionDefinition`
/// (stateVersion 2) over the spine's `SubagentIdentityProjection`, which
/// the subagent package registers when it is mounted:
/// `registry.with_native(Arc::new(subagent_identity(SubagentIdentityProjection, IdentityState::view)))`.
/// Its view is `null` or `{mode, label?, seq}`; summaries carry it.
pub fn subagent_identity<P>(definition: P, view: fn(&P::State) -> Value) -> NativeUnit<P>
where
    P: ProjectionDefinition,
    P::State: Default + PartialEq,
{
    NativeUnit {
        definition,
        owner: "@deepseek-ai/dsh-subagent",
        summary: true,
        view,
        // Every descriptor builds a new identity object; `null` to `null`
        // (the default, identity-less state) keeps the view.
        view_changed: |before, after, event| {
            event["type"] == "subagent/descriptor"
                && (*before != P::State::default() || *after != P::State::default())
        },
        failure: |_| None,
        reads: |name| name == "subagent/descriptor",
        // Checkpoint state `{identity?}`: the identity, or `null`.
        cached_view: |value| {
            let state = value.as_object()?;
            match state.get("identity") {
                None => Some(Value::Null),
                Some(identity) => {
                    let fields = identity.as_object()?;
                    fields.get("mode")?.as_str().filter(|mode| matches!(*mode, "one-shot" | "continuable"))?;
                    fields.get("seq")?.as_u64()?;
                    if fields.get("label").is_some_and(|label| !label.is_string()) {
                        return None;
                    }
                    Some(identity.clone())
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(cached: &str) -> Option<String> {
        let raw = RawValue::from_string(cached.to_owned()).unwrap();
        inbox::unit().read(&raw).map(|view| view.get().to_owned())
    }

    /// Codex sesshost1 should-fix: a v3 inbox checkpoint is read only when
    /// the whole `inboxStateSchema` state is valid (the original omits the
    /// unit otherwise); the view is the queues, extra keys stripped.
    #[test]
    fn inbox_checkpoints_validate_the_whole_state() {
        let valid = r#"{"queues":{"next-turn":[{"id":"m1","x":1}],"next-step":[],"extra":1},"claim":{"pending":[],"interrupted":[{"id":"m2"}]}}"#;
        assert_eq!(
            serde_json::from_str::<Value>(&read(valid).unwrap()).unwrap(),
            serde_json::json!({"next-turn": [{"id": "m1", "x": 1}], "next-step": []})
        );
        for invalid in [
            r#"{"queues":{"next-turn":[],"next-step":[]}}"#,
            r#"{"queues":{"next-turn":[{"id":1}],"next-step":[]},"claim":{"pending":[],"interrupted":[]}}"#,
            r#"{"queues":{"next-turn":[{}],"next-step":[]},"claim":{"pending":[],"interrupted":[]}}"#,
            r#"{"queues":{"next-turn":[["id"]],"next-step":[]},"claim":{"pending":[],"interrupted":[]}}"#,
            r#"{"queues":{"next-turn":[],"next-step":[]},"claim":{"pending":[null],"interrupted":[]}}"#,
            r#"{"queues":{"next-turn":[],"next-step":[]},"claim":{"pending":[]}}"#,
            r#"{"queues":[],"claim":{"pending":[],"interrupted":[]}}"#,
            r#"null"#,
        ] {
            assert_eq!(read(invalid), None, "{invalid}");
        }
    }
}
