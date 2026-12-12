//! `sessionProjections` (packages/session/session-projection): pure folds over
//! each agent's committed Session events.
//!
//! A domain registers one [`ProjectionDefinition`] per key and reads it with
//! [`ProjectionHandle::state_of`]. Every read first folds the events committed
//! since that Session's previous read, so a state always covers the whole
//! committed log, whichever path appended to it. For a pure fold this equals
//! the original's eager drive on every `session/event`. Not ported yet: the
//! client views (`wire`), change feeds, summaries and persisted checkpoints
//! (dsh-session-projection-cache).
use super::AgentHandle;
use crate::plugin_host::Context;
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

struct Registration {
    version: u32,
    state: TypeId,
    users: usize,
}

struct Cell {
    state: Box<dyn Any + Send + Sync>,
    /// Number of events folded into `state`.
    cursor: u64,
}

/// The `sessionProjections` service.
#[derive(Default)]
pub struct SessionProjections {
    registrations: Mutex<HashMap<&'static str, Registration>>,
    /// Folded states by Session id and key.
    cells: Mutex<HashMap<(String, &'static str), Cell>>,
}

impl SessionProjections {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Register a unit for the life of `ctx`'s fiber. A key may be shared by
    /// units with the same state version and state type.
    pub fn register<P: ProjectionDefinition>(
        self: &Arc<Self>,
        ctx: &Context,
        definition: P,
    ) -> Result<ProjectionHandle<P>, String> {
        crate::debug_assert_host_thread!();
        let key = definition.key();
        {
            let mut registrations = self.registrations.lock().unwrap();
            match registrations.get_mut(key) {
                Some(existing) if existing.version != definition.state_version() => {
                    return Err(format!(
                        "session projection key {key:?} is already registered at stateVersion {}; refusing to share it with stateVersion {}",
                        existing.version,
                        definition.state_version()
                    ));
                }
                Some(existing) if existing.state != TypeId::of::<P::State>() => {
                    return Err(format!(
                        "session projection key {key:?} is already registered with another state type"
                    ));
                }
                Some(existing) => existing.users += 1,
                None => {
                    registrations.insert(
                        key,
                        Registration {
                            version: definition.state_version(),
                            state: TypeId::of::<P::State>(),
                            users: 1,
                        },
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
                registrations.remove(key);
            }
        })?;
        Ok(ProjectionHandle {
            service: self.clone(),
            definition: Arc::new(definition),
        })
    }

    /// Drop every folded state of a Session that left its registry.
    pub fn forget(&self, session_id: &str) {
        crate::debug_assert_host_thread!();
        self.cells
            .lock()
            .unwrap()
            .retain(|(session, _), _| session != session_id);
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
        let definition = &*self.definition;
        let key = (agent.id(), definition.key());
        let mut cells = self.service.cells.lock().unwrap();
        let inherited = agent.inherited_event_count();
        let cell = cells.entry(key).or_insert_with(|| Cell {
            state: Box::new(definition.init(&agent.header(), inherited)),
            cursor: 0,
        });
        if !cell.state.is::<P::State>() {
            // Registration rejects a second state type for a key; a cell of
            // another type can only remain from a released registration.
            *cell = Cell {
                state: Box::new(definition.init(&agent.header(), inherited)),
                cursor: 0,
            };
        }
        let events = agent.snapshot_events(cell.cursor, None);
        let state = cell
            .state
            .downcast_mut::<P::State>()
            .expect("projection cell state type");
        let mut failure = None;
        for event in &events {
            if let Err(error) = definition.try_apply(state, event) {
                failure = Some(error);
                break;
            }
            cell.cursor += 1;
        }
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
}
