//! `sessionProjections` (packages/session/session-projection): pure folds over
//! each agent's committed Session events.
//!
//! A domain registers one [`ProjectionDefinition`] per key and reads it with
//! [`ProjectionHandle::state_of`]. Every read first folds the events committed
//! since that Session's previous read, so a state always covers the whole
//! committed log, whichever path appended to it.
//!
//! A unit registered with a [`WireView`] ([`SessionProjections::register_wire`])
//! is client-visible: [`SessionProjections::snapshot`] serves its view,
//! [`SessionProjections::summary_keys`] lists it unless it declares
//! `summary: false`, and the change feed ([`SessionProjections::on_changed`],
//! [`SessionProjections::on_event_changed`]) publishes its changed views while
//! [`SessionProjections::drive`] passes each committed event (`session/event`)
//! through every unit. The session host delivers the views to clients through
//! [`SessionProjections::wire_units`] (`ProjectionRegistry::with_live`).
//! Not ported: persisted checkpoints of these units (dsh-session-projection-cache).
use super::{AgentHandle, AgentRef};
use crate::plugin_host::Context;
use indexmap::IndexMap;
use serde_json::Value;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// One domain's fold (`ProjectionDefinition`). `apply` must be pure and
/// synchronous; a unit uninterested in an event leaves the state unchanged.
pub trait ProjectionDefinition: Send + Sync + 'static {
    type State: Clone + Send + Sync + 'static;
    /// The projection key this unit owns.
    fn key(&self) -> &'static str;
    /// Persisted-cache invalidation version; units sharing a key must agree.
    fn state_version(&self) -> u32;
    /// State for the empty log of the Session with this header.
    fn init(&self, header: &Value, inherited_event_count: u64) -> Self::State;
    /// Previous state plus one committed event.
    fn apply(&self, state: &mut Self::State, event: &Value);
    /// [`Self::apply`] for a unit whose fold can throw (ask 25: the
    /// original's inbox splice rejects an invalid splice). On `Err` the
    /// state must be left as it was before the event.
    fn try_apply(&self, state: &mut Self::State, event: &Value) -> Result<(), String> {
        self.apply(state, event);
        Ok(())
    }
}

/// State → wire value (`wire.view`); an `Err` is the original's throw.
pub type ViewFn<S> = Arc<dyn Fn(&S) -> Result<Value, String> + Send + Sync>;

/// A unit's client view (`ProjectionDefinition.wire`).
pub struct WireView<S> {
    /// State → wire value (`wire.view`).
    pub view: ViewFn<S>,
    /// `wire.viewSchema`: checks a view before it leaves the host; its error
    /// fails the read (snapshot) or stops the drive of that event.
    pub schema: Option<fn(&Value) -> Result<(), String>>,
    /// Whether a Session summary carries the unit (`wire.summary`, default `true`).
    pub summary: bool,
    /// The event types the fold reads (`None`: every event). The session
    /// host decodes only these for the unit; [`SessionProjections::drive`]
    /// recomputes the view only after them.
    pub reads: Option<fn(&str) -> bool>,
}

impl<S> WireView<S> {
    /// A view carried by summaries, reading every event, without a schema.
    pub fn new(view: impl Fn(&S) -> Value + Send + Sync + 'static) -> Self {
        Self::fallible(move |state| Ok(view(state)))
    }

    /// [`Self::new`] for a view that can fail.
    pub fn fallible(view: impl Fn(&S) -> Result<Value, String> + Send + Sync + 'static) -> Self {
        Self { view: Arc::new(view), schema: None, summary: true, reads: None }
    }
}

impl<S> Clone for WireView<S> {
    fn clone(&self) -> Self {
        Self { view: self.view.clone(), schema: self.schema, summary: self.summary, reads: self.reads }
    }
}

type AnyState = Box<dyn Any + Send + Sync>;

/// A registered unit with its state type erased.
trait ErasedUnit: Send + Sync {
    fn key(&self) -> &'static str;
    fn version(&self) -> u32;
    fn state_type(&self) -> TypeId;
    fn init(&self, header: &Value, inherited_event_count: u64) -> AnyState;
    fn try_apply(&self, state: &mut AnyState, event: &Value) -> Result<(), String>;
    /// `None` for a host-only unit.
    fn summary(&self) -> Option<bool>;
    fn reads(&self, event: &Value) -> bool;
    /// The schema-checked view; `None` for a host-only unit.
    fn view(&self, state: &AnyState) -> Option<Result<Value, String>>;
}

struct Erased<P: ProjectionDefinition> {
    definition: Arc<P>,
    wire: Option<WireView<P::State>>,
}

impl<P: ProjectionDefinition> ErasedUnit for Erased<P> {
    fn key(&self) -> &'static str {
        self.definition.key()
    }
    fn version(&self) -> u32 {
        self.definition.state_version()
    }
    fn state_type(&self) -> TypeId {
        TypeId::of::<P::State>()
    }
    fn init(&self, header: &Value, inherited_event_count: u64) -> AnyState {
        Box::new(self.definition.init(header, inherited_event_count))
    }
    fn try_apply(&self, state: &mut AnyState, event: &Value) -> Result<(), String> {
        let state = state.downcast_mut::<P::State>().ok_or("session projection state type")?;
        self.definition.try_apply(state, event)
    }
    fn summary(&self) -> Option<bool> {
        self.wire.as_ref().map(|wire| wire.summary)
    }
    fn reads(&self, event: &Value) -> bool {
        match self.wire.as_ref().and_then(|wire| wire.reads) {
            Some(reads) => event["type"].as_str().is_some_and(reads),
            None => true,
        }
    }
    fn view(&self, state: &AnyState) -> Option<Result<Value, String>> {
        let wire = self.wire.as_ref()?;
        let Some(state) = state.downcast_ref::<P::State>() else {
            return Some(Err("session projection state type".into()));
        };
        Some((wire.view)(state).and_then(|value| match wire.schema {
            Some(schema) => schema(&value).map(|()| value),
            None => Ok(value),
        }))
    }
}

/// The session host's face of one client-visible unit
/// (`projection_cache::native::Unit`).
struct ClientUnit(Arc<dyn ErasedUnit>);

/// The owner the session host reports for a unit registered here.
pub const CLIENT_UNIT_OWNER: &str = "@deepseek-ai/dsh-session-projection";

impl crate::projection_cache::native::Unit for ClientUnit {
    fn key(&self) -> &'static str {
        self.0.key()
    }
    fn owner(&self) -> &'static str {
        CLIENT_UNIT_OWNER
    }
    fn version(&self) -> u64 {
        self.0.version() as u64
    }
    fn summary(&self) -> bool {
        self.0.summary().unwrap_or(false)
    }
    fn init(&self, header: &Value, inherited_event_count: u64) -> AnyState {
        let state = self.0.init(header, inherited_event_count);
        Box::new(Folded { view: self.0.view(&state), state })
    }
    fn apply(&self, state: &mut AnyState, event: &Value) -> Result<bool, String> {
        let folded = state.downcast_mut::<Folded>().ok_or("session projection state type")?;
        self.0.try_apply(&mut folded.state, event)?;
        let view = self.0.view(&folded.state);
        let changed = match (&folded.view, &view) {
            (Some(Ok(before)), Some(Ok(after))) => before != after,
            _ => true,
        };
        folded.view = view;
        Ok(changed)
    }
    fn reads(&self, event_type: &str) -> bool {
        self.0.reads(&serde_json::json!({ "type": event_type }))
    }
    fn view(&self, state: &AnyState) -> Result<Box<serde_json::value::RawValue>, String> {
        let folded = state.downcast_ref::<Folded>().ok_or("session projection state type")?;
        let view = match &folded.view {
            Some(Ok(view)) => view.clone(),
            Some(Err(error)) => return Err(error.clone()),
            None => return Err(format!("session projection {:?} has no wire view", self.0.key())),
        };
        serde_json::value::to_raw_value(&view).map_err(|e| e.to_string())
    }
    /// Units registered here keep no persisted checkpoint.
    fn read(&self, _cached: &serde_json::value::RawValue) -> Option<Box<serde_json::value::RawValue>> {
        None
    }
}

/// A [`ClientUnit`] state with its last view, so a change is detected by value.
struct Folded {
    state: AnyState,
    view: Option<Result<Value, String>>,
}

struct Registration {
    unit: Arc<dyn ErasedUnit>,
    users: usize,
}

struct Cell {
    state: AnyState,
    /// Number of events folded into `state`.
    cursor: u64,
    /// The last view the change feed saw (`views[1]`); `None` when no
    /// listener observed the latest change.
    view: Option<Value>,
}

/// `onChanged` listener: the Session, the key, the view and the seq of the
/// event that changed it.
pub type ChangeListener = dyn Fn(&AgentRef, &'static str, &Value, u64) + Send + Sync;
/// `onEventChanged` listener: every changed `(key, view)` of one event, in
/// registration order, and that event's seq.
pub type EventChangeListener = dyn Fn(&AgentRef, &[(&'static str, Value)], u64) + Send + Sync;

#[derive(Default)]
struct Listeners {
    next: u64,
    changed: Vec<(u64, Arc<ChangeListener>)>,
    event: Vec<(u64, Arc<EventChangeListener>)>,
}

/// One consistent read of the client-visible units (`ProjectionSnapshot`).
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectionSnapshot {
    /// The seq of the last event every value reflects; -1 for an empty log.
    pub as_of_seq: i64,
    /// The view per key, in registration order.
    pub values: IndexMap<&'static str, Value>,
}

/// The `sessionProjections` service.
#[derive(Default)]
pub struct SessionProjections {
    /// Live registrations in registration order.
    registrations: Mutex<IndexMap<&'static str, Registration>>,
    /// Folded states by Session id and key.
    cells: Mutex<HashMap<(String, &'static str), Cell>>,
    listeners: Mutex<Listeners>,
}

/// The `session projection key ... is already registered with summary=...` text.
fn summary_text(summary: Option<bool>) -> &'static str {
    match summary {
        Some(true) => "true",
        Some(false) => "false",
        None => "undefined",
    }
}

impl SessionProjections {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Register a host-only unit for the life of `ctx`'s fiber. A key may be
    /// shared by units with the same state version, state type and summary
    /// membership.
    pub fn register<P: ProjectionDefinition>(
        self: &Arc<Self>,
        ctx: &Context,
        definition: P,
    ) -> Result<ProjectionHandle<P>, String> {
        self.acquire(ctx, definition, None)
    }

    /// Register a client-visible unit (`register` of a definition with `wire`).
    pub fn register_wire<P: ProjectionDefinition>(
        self: &Arc<Self>,
        ctx: &Context,
        definition: P,
        wire: WireView<P::State>,
    ) -> Result<ProjectionHandle<P>, String> {
        self.acquire(ctx, definition, Some(wire))
    }

    fn acquire<P: ProjectionDefinition>(
        self: &Arc<Self>,
        ctx: &Context,
        definition: P,
        wire: Option<WireView<P::State>>,
    ) -> Result<ProjectionHandle<P>, String> {
        crate::debug_assert_host_thread!();
        let definition = Arc::new(definition);
        let unit: Arc<dyn ErasedUnit> = Arc::new(Erased { definition: definition.clone(), wire });
        let key = unit.key();
        {
            let mut registrations = self.registrations.lock().unwrap();
            match registrations.get_mut(key) {
                Some(existing) if existing.unit.version() != unit.version() => {
                    return Err(format!(
                        "session projection key {key:?} is already registered at stateVersion {}; refusing to share it with stateVersion {}",
                        existing.unit.version(),
                        unit.version()
                    ));
                }
                Some(existing) if existing.unit.summary() != unit.summary() => {
                    return Err(format!(
                        "session projection key {key:?} is already registered with summary={}; refusing to share it with summary={}",
                        summary_text(existing.unit.summary()),
                        summary_text(unit.summary())
                    ));
                }
                Some(existing) if existing.unit.state_type() != TypeId::of::<P::State>() => {
                    return Err(format!(
                        "session projection key {key:?} is already registered with another state type"
                    ));
                }
                Some(existing) => existing.users += 1,
                None => {
                    registrations.insert(
                        key,
                        Registration { unit, users: 1 },
                    );
                }
            }
        }
        let service = Arc::downgrade(self);
        ctx.effect(move || {
            let Some(service) = service.upgrade() else {
                return;
            };
            let mut registrations = service.registrations.lock().unwrap();
            let released = registrations.get_mut(key).is_some_and(|registration| {
                registration.users -= 1;
                registration.users == 0
            });
            if released {
                registrations.shift_remove(key);
            }
        })?;
        Ok(ProjectionHandle { service: self.clone(), definition })
    }

    /// Drop every folded state of a Session that left its registry.
    pub fn forget(&self, session_id: &str) {
        crate::debug_assert_host_thread!();
        self.cells
            .lock()
            .unwrap()
            .retain(|(session, _), _| session != session_id);
    }

    /// The keys a Session summary carries (`summaryKeys()`): every
    /// client-visible key whose unit does not declare `summary: false`, in
    /// registration order.
    pub fn summary_keys(&self) -> Vec<&'static str> {
        self.registrations
            .lock()
            .unwrap()
            .values()
            .filter(|registration| registration.unit.summary() == Some(true))
            .map(|registration| registration.unit.key())
            .collect()
    }

    /// The registered client-visible units, in registration order, as the
    /// session host folds them (`ProjectionRegistry::with_live`). Each unit
    /// keeps its own state there; host reads here are unaffected.
    pub fn wire_units(&self) -> Vec<Arc<dyn crate::projection_cache::native::Unit>> {
        self.registrations
            .lock()
            .unwrap()
            .values()
            .filter(|registration| registration.unit.summary().is_some())
            .map(|registration| {
                Arc::new(ClientUnit(registration.unit.clone())) as Arc<dyn crate::projection_cache::native::Unit>
            })
            .collect()
    }

    /// One consistent cut over the client-visible units of one Session
    /// (`snapshot(session, keys)`): only the selected units (every one when
    /// `keys` is `None`) are folded; host-only units are not. A fold or view
    /// failure fails the read.
    pub fn snapshot(
        &self,
        agent: &dyn AgentHandle,
        keys: Option<&[&str]>,
    ) -> Result<ProjectionSnapshot, String> {
        crate::debug_assert_host_thread!();
        let units: Vec<Arc<dyn ErasedUnit>> = self
            .registrations
            .lock()
            .unwrap()
            .values()
            .filter(|registration| registration.unit.summary().is_some())
            .filter(|registration| keys.is_none_or(|keys| keys.contains(&registration.unit.key())))
            .map(|registration| registration.unit.clone())
            .collect();
        let mut values = IndexMap::new();
        let mut cells = self.cells.lock().unwrap();
        let mut end = None;
        for unit in units {
            let (cell, failure) = Self::advance(&mut cells, &*unit, agent, end);
            if let Some(error) = failure {
                return Err(error);
            }
            // Every later unit folds to the same cut.
            end = Some(cell.cursor);
            let view = unit.view(&cell.state).expect("a client-visible unit has a view")?;
            values.insert(unit.key(), view);
        }
        drop(cells);
        let end = end.unwrap_or_else(|| agent.snapshot_events(0, None).len() as u64);
        Ok(ProjectionSnapshot { as_of_seq: end as i64 - 1, values })
    }

    /// Fold one unit's cell of `agent` up to (not including) event `end`
    /// (the committed end when `None`). A failing fold stops at the failing
    /// event, leaves the cell before it, and is returned beside the cell.
    fn advance<'a>(
        cells: &'a mut HashMap<(String, &'static str), Cell>,
        unit: &dyn ErasedUnit,
        agent: &dyn AgentHandle,
        end: Option<u64>,
    ) -> (&'a mut Cell, Option<String>) {
        let fresh = || Cell {
            state: unit.init(&agent.header(), agent.inherited_event_count()),
            cursor: 0,
            view: None,
        };
        let cell = cells.entry((agent.id(), unit.key())).or_insert_with(fresh);
        if Any::type_id(&*cell.state) != unit.state_type() {
            // Registration rejects a second state type for a key; a cell of
            // another type can only remain from a released registration.
            *cell = fresh();
        }
        if end.is_some_and(|end| cell.cursor >= end) {
            return (cell, None);
        }
        for event in agent.snapshot_events(cell.cursor, end) {
            if let Err(error) = unit.try_apply(&mut cell.state, &event) {
                return (cell, Some(error));
            }
            cell.cursor += 1;
            // An unobserved change drops the compared view (`views[1]`).
            if unit.reads(&event) {
                cell.view = None;
            }
        }
        (cell, None)
    }

    /// Subscribe to the change feed (`onChanged`) for the life of `ctx`'s
    /// fiber: called once per client-visible unit whose view changed, per
    /// committed event.
    pub fn on_changed(self: &Arc<Self>, ctx: &Context, listener: Arc<ChangeListener>) -> Result<crate::plugin_host::Effect, String> {
        let id = {
            let mut listeners = self.listeners.lock().unwrap();
            listeners.next += 1;
            let id = listeners.next;
            listeners.changed.push((id, listener));
            id
        };
        let service = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(service) = service.upgrade() {
                service.listeners.lock().unwrap().changed.retain(|(known, _)| *known != id);
            }
        })
    }

    /// Subscribe to the event-level change feed (`onEventChanged`) for the
    /// life of `ctx`'s fiber: called once per committed event that changed at
    /// least one client-visible unit's view, after the [`Self::on_changed`]
    /// listeners.
    pub fn on_event_changed(
        self: &Arc<Self>,
        ctx: &Context,
        listener: Arc<EventChangeListener>,
    ) -> Result<crate::plugin_host::Effect, String> {
        let id = {
            let mut listeners = self.listeners.lock().unwrap();
            listeners.next += 1;
            let id = listeners.next;
            listeners.event.push((id, listener));
            id
        };
        let service = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(service) = service.upgrade() {
                service.listeners.lock().unwrap().event.retain(|(known, _)| *known != id);
            }
        })
    }

    /// The eager drive of one committed event (`session/event`): every
    /// registered unit folds it in registration order; a client-visible unit
    /// whose view changed is published to the change feed. Views are only
    /// computed while a listener exists. A fold or view failure stops the
    /// event there (the original throws): the changes collected before it are
    /// still published, and the failure is returned.
    pub fn drive(&self, agent: &AgentRef, event: &Value) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        let Some(seq) = event["seq"].as_u64() else {
            return Ok(());
        };
        let (changed, event_listeners) = {
            let listeners = self.listeners.lock().unwrap();
            (
                listeners.changed.iter().map(|(_, listener)| listener.clone()).collect::<Vec<_>>(),
                listeners.event.iter().map(|(_, listener)| listener.clone()).collect::<Vec<_>>(),
            )
        };
        let observed = !changed.is_empty() || !event_listeners.is_empty();
        let units: Vec<Arc<dyn ErasedUnit>> =
            self.registrations.lock().unwrap().values().map(|registration| registration.unit.clone()).collect();
        let mut changes: Vec<(&'static str, Value)> = Vec::new();
        let mut failure = None;
        {
            let mut cells = self.cells.lock().unwrap();
            for unit in units {
                let folded = (|| -> Result<Option<Value>, String> {
                    let (cell, failure) = Self::advance(&mut cells, &*unit, &**agent, Some(seq));
                    if let Some(error) = failure {
                        return Err(error);
                    }
                    if cell.cursor > seq {
                        // An earlier reader already folded this event.
                        return Ok(None);
                    }
                    unit.try_apply(&mut cell.state, event)?;
                    cell.cursor = seq + 1;
                    if unit.summary().is_none() || !unit.reads(event) {
                        return Ok(None);
                    }
                    if !observed {
                        cell.view = None;
                        return Ok(None);
                    }
                    let view = unit.view(&cell.state).expect("a client-visible unit has a view")?;
                    if cell.view.as_ref() == Some(&view) {
                        return Ok(None);
                    }
                    cell.view = Some(view.clone());
                    Ok(Some(view))
                })();
                match folded {
                    Ok(Some(view)) => changes.push((unit.key(), view)),
                    Ok(None) => {}
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                }
            }
        }
        for (key, view) in &changes {
            for listener in &changed {
                listener(agent, key, view, seq);
            }
        }
        if !changes.is_empty() {
            for listener in &event_listeners {
                listener(agent, &changes, seq);
            }
        }
        failure.map_or(Ok(()), Err)
    }
}

/// A registered unit (`ProjectionHandle`); it stays readable after its
/// registration is released.
pub struct ProjectionHandle<P: ProjectionDefinition> {
    service: Arc<SessionProjections>,
    definition: Arc<P>,
}

impl<P: ProjectionDefinition> Clone for ProjectionHandle<P> {
    fn clone(&self) -> Self {
        Self {
            service: self.service.clone(),
            definition: self.definition.clone(),
        }
    }
}

impl<P: ProjectionDefinition> ProjectionHandle<P> {
    /// The state at the agent's current committed end (`handle.stateOf`).
    /// A failing fold (see [`ProjectionDefinition::try_apply`]) yields the
    /// state before the failing event; [`Self::try_state_of`] reports it.
    pub fn state_of(&self, agent: &dyn AgentHandle) -> P::State {
        self.fold(agent).0
    }

    /// `handle.stateOf` with the fold's failure (ask 25): the failing event
    /// is not consumed, so every later read fails the same way.
    pub fn try_state_of(&self, agent: &dyn AgentHandle) -> Result<P::State, String> {
        match self.fold(agent) {
            (state, None) => Ok(state),
            (_, Some(error)) => Err(error),
        }
    }

    fn fold(&self, agent: &dyn AgentHandle) -> (P::State, Option<String>) {
        crate::debug_assert_host_thread!();
        let unit = Erased { definition: self.definition.clone(), wire: None };
        let mut cells = self.service.cells.lock().unwrap();
        let (cell, failure) = SessionProjections::advance(&mut cells, &unit, agent, None);
        let state = cell.state.downcast_ref::<P::State>().expect("projection cell state type");
        (state.clone(), failure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Count;
    impl ProjectionDefinition for Count {
        type State = u64;
        fn key(&self) -> &'static str {
            "count"
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _header: &Value, _inherited: u64) -> u64 {
            0
        }
        fn apply(&self, state: &mut u64, event: &Value) {
            if event["type"] == "turn/start" {
                *state += 1;
            }
        }
    }

    struct Log(Mutex<Vec<Arc<Value>>>);
    impl AgentHandle for Log {
        fn id(&self) -> String {
            "s".into()
        }
        fn header(&self) -> Value {
            Value::Null
        }
        fn cwd(&self) -> String {
            String::new()
        }
        fn context(&self) -> Context {
            unreachable!()
        }
        fn append(
            &self,
            kind: &str,
            _: Value,
            _: Option<Vec<u64>>,
            _: bool,
        ) -> Result<u64, String> {
            let mut events = self.0.lock().unwrap();
            let seq = events.len();
            events.push(Arc::new(serde_json::json!({"type": kind, "seq": seq})));
            Ok(seq as u64)
        }
        fn messages(&self) -> Result<Vec<Value>, String> {
            Ok(Vec::new())
        }
        fn inject(&self, _: Value) -> Result<(), String> {
            Ok(())
        }
        fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
            self.0.lock().unwrap().get(seq as usize).cloned()
        }
        fn snapshot_events(&self, from: u64, _to: Option<u64>) -> Vec<Arc<Value>> {
            self.0.lock().unwrap()[from as usize..].to_vec()
        }
        fn status(&self) -> super::super::AgentStatusKind {
            super::super::AgentStatusKind::Idle
        }
    }

    #[test]
    fn reads_fold_only_new_events() {
        let service = SessionProjections::new();
        let handle = ProjectionHandle {
            service: service.clone(),
            definition: Arc::new(Count),
        };
        let log = Log(Mutex::default());
        log.append("turn/start", Value::Null, None, false).unwrap();
        assert_eq!(handle.state_of(&log), 1);
        log.append("step/start", Value::Null, None, false).unwrap();
        log.append("turn/start", Value::Null, None, false).unwrap();
        assert_eq!(handle.state_of(&log), 2);
        assert_eq!(handle.state_of(&log), 2);
        service.forget("s");
        assert_eq!(handle.state_of(&log), 2);
    }

    struct Strict;
    impl ProjectionDefinition for Strict {
        type State = u64;
        fn key(&self) -> &'static str {
            "strict"
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _header: &Value, _inherited: u64) -> u64 {
            0
        }
        fn apply(&self, _state: &mut u64, _event: &Value) {}
        fn try_apply(&self, state: &mut u64, event: &Value) -> Result<(), String> {
            if event["type"] == "bad" {
                return Err("invalid splice".into());
            }
            *state += 1;
            Ok(())
        }
    }

    /// Ask 25: a failing fold is reported and the failing event is not
    /// consumed.
    #[test]
    fn a_failing_fold_reports_and_stops_at_the_event() {
        let handle = ProjectionHandle {
            service: SessionProjections::new(),
            definition: Arc::new(Strict),
        };
        let log = Log(Mutex::default());
        log.append("ok", Value::Null, None, false).unwrap();
        log.append("bad", Value::Null, None, false).unwrap();
        log.append("ok", Value::Null, None, false).unwrap();
        assert_eq!(handle.try_state_of(&log).unwrap_err(), "invalid splice");
        assert_eq!(handle.state_of(&log), 1);
        assert!(
            handle.try_state_of(&log).is_err(),
            "the failing event was consumed"
        );
    }

    // ---- client views and the change feed (session-projection registry.spec.ts, summary.spec.ts)

    use crate::plugins::context::testkit;
    use crate::projection_cache::native::Unit as _;
    use crate::plugins::FnPlugin;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn harness() -> (tempfile::TempDir, Context, Arc<SessionProjections>) {
        let dir = testkit::scratch("projections");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        let projections = SessionProjections::new();
        (dir, ctx, projections)
    }

    /// A child fiber of `ctx` and a context on it.
    fn child(ctx: &Context) -> (Arc<crate::plugin_host::Fiber>, Context) {
        fn apply(_: &Context, _: Value) -> Result<(), String> {
            Ok(())
        }
        let fiber = testkit::mount(ctx, Arc::new(FnPlugin { name: "child", inject: &[], apply }), Value::Null);
        let inner = ctx.for_fiber(fiber.clone());
        (fiber, inner)
    }

    /// A Session log that drives `projections` on each append, as the
    /// `session/event` listener does.
    struct Session {
        log: Arc<Log>,
        agent: AgentRef,
    }
    fn session(id: &str) -> Session {
        let log = Arc::new(Log(Mutex::default()));
        let agent: AgentRef = Arc::new(Named(id.into(), log.clone()));
        Session { log, agent }
    }
    impl Session {
        fn push(&self, projections: Option<&SessionProjections>, kind: &str, data: Value) -> u64 {
            let seq = {
                let mut events = self.log.0.lock().unwrap();
                let seq = events.len() as u64;
                events.push(Arc::new(json!({"type": kind, "seq": seq, "data": data})));
                seq
            };
            if let Some(projections) = projections {
                let event = self.log.event_at(seq).unwrap();
                let _ = projections.drive(&self.agent, &event);
            }
            seq
        }
        fn mark(&self, projections: &SessionProjections, marks: &[&str]) -> u64 {
            self.push(Some(projections), "test/mark", json!({ "marks": marks }))
        }
    }
    struct Named(String, Arc<Log>);
    impl AgentHandle for Named {
        fn id(&self) -> String {
            self.0.clone()
        }
        fn header(&self) -> Value {
            Value::Null
        }
        fn cwd(&self) -> String {
            String::new()
        }
        fn context(&self) -> Context {
            unreachable!()
        }
        fn append(&self, kind: &str, data: Value, seqs: Option<Vec<u64>>, surface: bool) -> Result<u64, String> {
            self.1.append(kind, data, seqs, surface)
        }
        fn messages(&self) -> Result<Vec<Value>, String> {
            Ok(Vec::new())
        }
        fn inject(&self, _: Value) -> Result<(), String> {
            Ok(())
        }
        fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
            self.1.event_at(seq)
        }
        fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
            let events = self.1 .0.lock().unwrap();
            let to = to.map_or(events.len(), |to| to as usize);
            events[from as usize..to].to_vec()
        }
        fn status(&self) -> super::super::AgentStatusKind {
            super::super::AgentStatusKind::Idle
        }
    }

    /// `marksUnit`: the latest test/mark wins.
    #[derive(Clone)]
    struct Marks(&'static str);
    impl ProjectionDefinition for Marks {
        type State = Option<Value>;
        fn key(&self) -> &'static str {
            self.0
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _: &Value, _: u64) -> Option<Value> {
            None
        }
        fn apply(&self, state: &mut Option<Value>, event: &Value) {
            if event["type"] == "test/mark" {
                *state = Some(event["data"].clone());
            }
        }
    }
    fn marks_view(state: &Option<Value>) -> Value {
        state.clone().unwrap_or_else(|| json!({"marks": []}))
    }
    fn marks_wire() -> WireView<Option<Value>> {
        WireView::new(marks_view)
    }

    /// `countUnit`: host-only, counts every event.
    struct Counting;
    impl ProjectionDefinition for Counting {
        type State = u64;
        fn key(&self) -> &'static str {
            "test/count"
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _: &Value, _: u64) -> u64 {
            0
        }
        fn apply(&self, state: &mut u64, _: &Value) {
            *state += 1;
        }
    }

    #[test]
    fn drives_a_registered_unit_and_snapshots_the_current_value() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let s = session("s");
        s.mark(&projections, &["a"]);
        s.mark(&projections, &["a", "b"]);
        let snapshot = projections.snapshot(&*s.agent, None).unwrap();
        assert_eq!(snapshot.values["test/marks"], json!({"marks": ["a", "b"]}));
        assert_eq!(snapshot.as_of_seq, 1);
    }

    #[test]
    fn builds_the_cell_lazily_for_a_unit_registered_after_events() {
        let (_dir, ctx, projections) = harness();
        let s = session("s");
        s.mark(&projections, &["pre-registration"]);
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        assert_eq!(projections.snapshot(&*s.agent, None).unwrap().values["test/marks"], json!({"marks": ["pre-registration"]}));
        s.mark(&projections, &["after"]);
        assert_eq!(projections.snapshot(&*s.agent, None).unwrap().values["test/marks"], json!({"marks": ["after"]}));
    }

    #[test]
    fn serves_the_init_view_and_as_of_seq_minus_one_for_an_empty_log() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let snapshot = projections.snapshot(&*session("s").agent, None).unwrap();
        assert_eq!(snapshot.as_of_seq, -1);
        assert_eq!(snapshot.values["test/marks"], json!({"marks": []}));
    }

    type Seen = Arc<Mutex<Vec<String>>>;

    #[test]
    fn notifies_on_changed_with_the_view_and_the_causing_seq_and_skips_unchanged_views() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_changed(&ctx, Arc::new(move |agent: &AgentRef, key: &'static str, value: &Value, seq: u64| {
                sink.lock().unwrap().push(format!("{}:{key}:{value}:{seq}", agent.id()));
            }))
            .unwrap();
        let s = session("s");
        let seq = s.mark(&projections, &["a"]);
        s.push(Some(&projections), "turn/start", json!({"turn": 1}));
        assert_eq!(*seen.lock().unwrap(), [format!("s:test/marks:{}:{seq}", json!({"marks": ["a"]}))]);
    }

    #[test]
    fn notifies_on_event_changed_once_per_event_in_registration_order() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        projections.register(&ctx, Counting).unwrap();
        fn upper(state: &Option<Value>) -> Value {
            let marks: Vec<String> = state.as_ref().map_or(Vec::new(), |state| {
                state["marks"].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_uppercase()).collect()
            });
            json!({ "marks": marks })
        }
        projections.register_wire(&ctx, Marks("test/stable-view"), WireView::new(upper)).unwrap();
        let order: Seen = Seen::default();
        let (keys, events) = (order.clone(), order.clone());
        projections
            .on_changed(&ctx, Arc::new(move |_: &AgentRef, key: &'static str, _: &Value, _: u64| {
                keys.lock().unwrap().push(format!("key:{key}"));
            }))
            .unwrap();
        projections
            .on_event_changed(&ctx, Arc::new(move |_: &AgentRef, changes: &[(&'static str, Value)], seq: u64| {
                events.lock().unwrap().push(format!("event:{}:{seq}", serde_json::to_string(changes).unwrap()));
            }))
            .unwrap();
        let s = session("s");
        let seq = s.mark(&projections, &["a"]);
        // Host-only and unchanged views publish nothing.
        s.push(Some(&projections), "turn/start", json!({"turn": 1}));
        assert_eq!(
            *order.lock().unwrap(),
            [
                "key:test/marks".to_owned(),
                "key:test/stable-view".to_owned(),
                format!(
                    "event:{}:{seq}",
                    json!([["test/marks", {"marks": ["a"]}], ["test/stable-view", {"marks": ["A"]}]])
                ),
            ]
        );
    }

    #[test]
    fn still_delivers_the_changes_made_before_a_later_unit_fails() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        fn invalid(_: &Value) -> Result<(), String> {
            Err("Expected array, received number".into())
        }
        projections
            .register_wire(&ctx, Marks("test/stable-view"), WireView { schema: Some(invalid), ..marks_wire() })
            .unwrap();
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_event_changed(&ctx, Arc::new(move |_: &AgentRef, changes: &[(&'static str, Value)], seq: u64| {
                sink.lock().unwrap().push(format!("{}:{seq}", serde_json::to_string(changes).unwrap()));
            }))
            .unwrap();
        let s = session("s");
        s.push(None, "test/mark", json!({"marks": ["a"]}));
        let event = s.log.event_at(0).unwrap();
        assert_eq!(projections.drive(&s.agent, &event).unwrap_err(), "Expected array, received number");
        assert_eq!(*seen.lock().unwrap(), [format!("{}:0", json!([["test/marks", {"marks": ["a"]}]]))]);
    }

    static VIEWS: AtomicUsize = AtomicUsize::new(0);
    fn counted_view(state: &Option<Value>) -> Value {
        VIEWS.fetch_add(1, Ordering::SeqCst);
        marks_view(state)
    }

    #[test]
    fn computes_no_view_without_a_listener_and_stops_after_the_listener_unloads() {
        let (_dir, ctx, projections) = harness();
        let handle = projections.register_wire(&ctx, Marks("test/counted"), WireView::new(counted_view)).unwrap();
        let s = session("s");
        s.mark(&projections, &["a"]);
        s.mark(&projections, &["b"]);
        assert_eq!(handle.state_of(&*s.agent), Some(json!({"marks": ["b"]})));
        assert_eq!(VIEWS.load(Ordering::SeqCst), 0, "a view was computed without a listener");
        let (fiber, inner) = child(&ctx);
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_event_changed(&inner, Arc::new(move |_: &AgentRef, changes: &[(&'static str, Value)], _: u64| {
                sink.lock().unwrap().push(serde_json::to_string(changes).unwrap());
            }))
            .unwrap();
        s.mark(&projections, &["live"]);
        assert_eq!(VIEWS.load(Ordering::SeqCst), 1);
        fiber.stop(&ctx);
        s.mark(&projections, &["after-stop"]);
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert_eq!(VIEWS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn publishes_the_first_view_after_an_unobserved_change() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let s = session("s");
        s.mark(&projections, &["same"]);
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_changed(&ctx, Arc::new(move |_: &AgentRef, _: &'static str, value: &Value, _: u64| {
                sink.lock().unwrap().push(value.to_string());
            }))
            .unwrap();
        // The view equals the one before the listener existed, but no
        // listener saw it: it is published.
        s.mark(&projections, &["same"]);
        // Now an equal view is suppressed.
        s.mark(&projections, &["same"]);
        assert_eq!(*seen.lock().unwrap(), [json!({"marks": ["same"]}).to_string()]);
    }

    #[test]
    fn drives_each_session_independently() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let (one, two) = (session("one"), session("two"));
        one.mark(&projections, &["one"]);
        two.mark(&projections, &["two"]);
        assert_eq!(projections.snapshot(&*one.agent, None).unwrap().values["test/marks"], json!({"marks": ["one"]}));
        assert_eq!(projections.snapshot(&*two.agent, None).unwrap().values["test/marks"], json!({"marks": ["two"]}));
    }

    #[test]
    fn snapshots_exclude_host_only_units_and_fold_only_selected_keys() {
        let (_dir, ctx, projections) = harness();
        projections.register_wire(&ctx, Marks("test/marks"), marks_wire()).unwrap();
        let count = projections.register(&ctx, Counting).unwrap();
        let s = session("s");
        s.push(None, "test/mark", json!({"marks": ["a", "b"]}));
        let values = projections.snapshot(&*s.agent, None).unwrap().values;
        assert_eq!(values.keys().copied().collect::<Vec<_>>(), ["test/marks"]);
        assert_eq!(count.state_of(&*s.agent), 1);
        fn failing(_: &Value) -> Result<(), String> {
            Err("unselected unit failed".into())
        }
        projections
            .register_wire(&ctx, Marks("test/stable-view"), WireView { schema: Some(failing), ..marks_wire() })
            .unwrap();
        assert_eq!(
            projections.snapshot(&*s.agent, Some(&["test/marks"])).unwrap().values.keys().copied().collect::<Vec<_>>(),
            ["test/marks"]
        );
        assert_eq!(projections.snapshot(&*s.agent, None).unwrap_err(), "unselected unit failed");
    }

    #[test]
    fn releases_units_and_listeners_with_their_owning_fiber() {
        let (_dir, ctx, projections) = harness();
        let (fiber, inner) = child(&ctx);
        let first = projections.register_wire(&inner, Marks("test/marks"), marks_wire()).unwrap();
        let _second = projections.register_wire(&ctx, Marks("test/kept"), marks_wire()).unwrap();
        let seen: Seen = Seen::default();
        let sink = seen.clone();
        projections
            .on_changed(&inner, Arc::new(move |_: &AgentRef, key: &'static str, _: &Value, _: u64| {
                sink.lock().unwrap().push(key.to_owned());
            }))
            .unwrap();
        let s = session("s");
        s.mark(&projections, &["live"]);
        assert_eq!(*seen.lock().unwrap(), ["test/marks", "test/kept"]);
        fiber.stop(&ctx);
        s.mark(&projections, &["after-dispose"]);
        assert_eq!(seen.lock().unwrap().len(), 2);
        let values = projections.snapshot(&*s.agent, None).unwrap().values;
        assert_eq!(values.keys().copied().collect::<Vec<_>>(), ["test/kept"]);
        // A retained handle stays readable.
        assert_eq!(first.state_of(&*s.agent), Some(json!({"marks": ["after-dispose"]})));
        assert_eq!(projections.wire_units().len(), 1);
    }

    #[test]
    fn summary_keys_follow_the_registrations_and_refuse_a_membership_change() {
        let (_dir, ctx, projections) = harness();
        assert!(projections.summary_keys().is_empty());
        let (fiber, inner) = child(&ctx);
        projections.register_wire(&inner, Marks("test/summary-kept"), marks_wire()).unwrap();
        projections
            .register_wire(&ctx, Marks("test/summary-excluded"), WireView { summary: false, ..marks_wire() })
            .unwrap();
        projections.register(&ctx, Counting).unwrap();
        assert_eq!(projections.summary_keys(), ["test/summary-kept"]);
        let error = projections
            .register_wire(&ctx, Marks("test/summary-kept"), WireView { summary: false, ..marks_wire() })
            .err()
            .unwrap();
        assert_eq!(
            error,
            "session projection key \"test/summary-kept\" is already registered with summary=true; refusing to share it with summary=false"
        );
        let error = projections.register(&ctx, Marks("test/summary-kept")).err().unwrap();
        assert!(error.ends_with("summary=true; refusing to share it with summary=undefined"), "{error}");
        fiber.stop(&ctx);
        assert!(projections.summary_keys().is_empty());
    }

    /// The session host's face: a client unit folds and reports changed views.
    #[test]
    fn wire_units_fold_for_the_session_host() {
        let (_dir, ctx, projections) = harness();
        projections.register(&ctx, Counting).unwrap();
        projections
            .register_wire(&ctx, Marks("test/marks"), WireView { summary: false, reads: Some(|name| name == "test/mark"), ..marks_wire() })
            .unwrap();
        let units = projections.wire_units();
        assert_eq!(units.len(), 1);
        let unit = &units[0];
        assert_eq!((unit.key(), unit.version(), unit.summary(), unit.owner()), ("test/marks", 1, false, CLIENT_UNIT_OWNER));
        assert!(unit.reads("test/mark") && !unit.reads("turn/start"));
        let mut state = unit.init(&Value::Null, 0);
        assert_eq!(unit.view(&state).unwrap().get(), r#"{"marks":[]}"#);
        let mark = json!({"type": "test/mark", "seq": 0, "data": {"marks": ["a"]}});
        assert!(unit.apply(&mut state, &mark).unwrap());
        assert!(!unit.apply(&mut state, &mark).unwrap(), "an equal view is not a change");
        assert_eq!(unit.view(&state).unwrap().get(), r#"{"marks":["a"]}"#);
        assert!(unit.read(&serde_json::value::RawValue::from_string("{}".into()).unwrap()).is_none());
    }
}
