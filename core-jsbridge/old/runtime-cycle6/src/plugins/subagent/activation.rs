//! Resident activations, capacity slots, per-child serialization and the
//! local result fold (packages/subagent/subagent/src/activation.ts), plus
//! the promise and abort-signal shapes the manager uses.
use super::assistant_output::AssistantOutputFold;
use super::consumed_work::{fold_consumed_work_for_event, ConsumedWork};
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{AgentEvent, AgentRc, OwnedChild};
use super::lifecycle::epoch_stop_reason;
use super::structured::StructuredAttachment;
use super::types::{StopReason, SubagentResult};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// A settable shared value (`Promise.withResolvers()`): the first
/// settlement wins and every waiter sees it.
pub struct Deferred<T> {
    inner: Arc<(Mutex<Option<T>>, watch::Sender<bool>)>,
}

impl<T> Clone for Deferred<T> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

impl<T: Clone + Send + 'static> Default for Deferred<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Send + 'static> Deferred<T> {
    pub fn new() -> Self {
        Self { inner: Arc::new((Mutex::new(None), watch::channel(false).0)) }
    }

    /// Settle once; later settlements are ignored.
    pub fn settle(&self, value: T) {
        let mut slot = self.inner.0.lock().unwrap();
        if slot.is_none() {
            *slot = Some(value);
            drop(slot);
            self.inner.1.send_replace(true);
        }
    }

    pub fn peek(&self) -> Option<T> {
        self.inner.0.lock().unwrap().clone()
    }

    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Await the settlement.
    pub fn wait(&self) -> BoxFuture<'static, T> {
        let this = self.clone();
        Box::pin(async move {
            let mut ready = this.inner.1.subscribe();
            let _ = ready.wait_for(|settled| *settled).await;
            this.peek().expect("settled deferred")
        })
    }
}

/// An `AbortController`.
#[derive(Clone)]
pub struct AbortController {
    sender: watch::Sender<bool>,
}

impl Default for AbortController {
    fn default() -> Self {
        Self { sender: watch::channel(false).0 }
    }
}

impl AbortController {
    pub fn signal(&self) -> Signal {
        self.sender.subscribe()
    }
    pub fn abort(&self) {
        self.sender.send_replace(true);
    }
}

/// `signal.aborted`.
pub fn aborted(signal: &Signal) -> bool {
    *signal.borrow()
}

/// `signal.throwIfAborted()`.
pub fn throw_if_aborted(signal: &Signal) -> Result<(), Failure> {
    if aborted(signal) {
        Err(Failure::Aborted)
    } else {
        Ok(())
    }
}

/// `AbortSignal.any(signals)`.
pub fn any_signal(signals: Vec<Signal>) -> Signal {
    let (sender, receiver) = watch::channel(signals.iter().any(aborted));
    if !*receiver.borrow() {
        for mut signal in signals {
            let sender = sender.clone();
            tokio::spawn(async move {
                tokio::select! {
                    fired = signal.wait_for(|value| *value) => {
                        if fired.is_ok() {
                            sender.send_replace(true);
                        }
                    }
                    () = sender.closed() => {}
                }
            });
        }
    }
    receiver
}

/// Releases one capacity slot; idempotent.
pub type SlotRelease = Arc<dyn Fn() + Send + Sync>;

/// Capacity slots of one subagent tree (`ActivationPool`).
#[derive(Default)]
pub struct ActivationPool {
    slots: Arc<Mutex<HashSet<u64>>>,
    next: AtomicU64,
}

impl ActivationPool {
    pub fn size(&self) -> usize {
        self.slots.lock().unwrap().len()
    }

    /// Claim one slot or refuse at `capacity`.
    pub fn reserve(&self, capacity: u64) -> Result<SlotRelease, Failure> {
        let mut slots = self.slots.lock().unwrap();
        if slots.len() as u64 >= capacity {
            return Err(SubagentError::new(
                format!(
                    "subagent limit reached (active child limit: {capacity}); wait for an existing child to finish or complete this work with the current agents"
                ),
                SubagentErrorCode::ActivationLimitReached,
            )
            .into());
        }
        let slot = self.next.fetch_add(1, Ordering::Relaxed);
        slots.insert(slot);
        let pool = self.slots.clone();
        Ok(Arc::new(move || {
            pool.lock().unwrap().remove(&slot);
        }))
    }
}

/// Serializes the operations on one child id (`ChildLock`): each runs after
/// the previous one settled, whatever its outcome.
#[derive(Default)]
pub struct ChildLock {
    tails: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl ChildLock {
    pub async fn run<T, F>(&self, child_id: &str, operation: F) -> T
    where
        F: std::future::Future<Output = T>,
    {
        let lock = self
            .tails
            .lock()
            .unwrap()
            .entry(child_id.to_owned())
            .or_default()
            .clone();
        let guard = lock.clone().lock_owned().await;
        let result = operation.await;
        drop(guard);
        let mut tails = self.tails.lock().unwrap();
        if tails.get(child_id).is_some_and(|tail| Arc::ptr_eq(tail, &lock) && Arc::strong_count(&lock) == 2) {
            tails.remove(child_id);
        }
        result
    }
}

/// Who receives a child's settlement (`SubagentActivationSpec.delivery`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Parent,
    Caller,
}

/// A run whose child lives outside this process (`SubagentRun`).
#[derive(Clone)]
pub struct SubagentRun {
    pub id: String,
    pub result: Deferred<Result<SubagentResult, Failure>>,
    pub dispose: Arc<dyn Fn() -> BoxFuture<'static, Result<(), Failure>> + Send + Sync>,
}

/// The mutable part of a local activation.
pub struct LocalState {
    pub output: AssistantOutputFold,
    pub work: ConsumedWork,
    /// The first error the output fold threw (`outputFailure`).
    pub output_failure: Option<Failure>,
    /// The first error the stop-reason fold threw (`workFailure`).
    pub work_failure: Option<Failure>,
    pub failure_at: Option<u64>,
    pub poke: Deferred<()>,
    pub omit_closing_text: bool,
}

pub enum ActivationKind {
    Local {
        handle: OwnedChild,
        structured: Option<Arc<StructuredAttachment>>,
        state: Mutex<LocalState>,
    },
    External {
        run: SubagentRun,
        controller: AbortController,
    },
}

/// One resident activation (`Activation`).
pub struct Activation {
    pub release_slot: SlotRelease,
    pub child_id: String,
    pub run_id: String,
    pub provider: String,
    pub root: AgentRc,
    pub ancestors: Vec<String>,
    pub path: Option<String>,
    pub delivery: Delivery,
    pub result: Deferred<Result<SubagentResult, Failure>>,
    pub closing: Mutex<Option<Deferred<Result<(), Failure>>>>,
    pub accepted: Mutex<bool>,
    pub maintenance: bool,
    pub kind: ActivationKind,
}

impl Activation {
    pub fn is_local(&self) -> bool {
        matches!(self.kind, ActivationKind::Local { .. })
    }

    /// `activation.closing`.
    pub fn closing(&self) -> Option<Deferred<Result<(), Failure>>> {
        self.closing.lock().unwrap().clone()
    }

    /// `activationAgent(activation)`.
    pub fn agent(&self) -> Option<AgentRc> {
        match &self.kind {
            ActivationKind::Local { handle, .. } => Some(handle.agent.clone()),
            ActivationKind::External { .. } => None,
        }
    }

    pub fn local_state(&self) -> Option<&Mutex<LocalState>> {
        match &self.kind {
            ActivationKind::Local { state, .. } => Some(state),
            ActivationKind::External { .. } => None,
        }
    }

    /// `requireLocalActivation(activation)`: the child agent.
    pub fn require_local(&self) -> Result<AgentRc, Failure> {
        self.agent().ok_or_else(|| {
            SubagentError::new(
                format!("subagent \"{}\" does not accept follow-up input", self.child_id),
                SubagentErrorCode::NotContinuable,
            )
            .into()
        })
    }

    pub fn structured(&self) -> Option<Arc<StructuredAttachment>> {
        match &self.kind {
            ActivationKind::Local { structured, .. } => structured.clone(),
            ActivationKind::External { .. } => None,
        }
    }

    /// The current settlement observation (`activation.poke`).
    pub fn poke(&self) -> Option<Deferred<()>> {
        self.local_state().map(|state| state.lock().unwrap().poke.clone())
    }
}

/// `observeLocalFailure(activation, wake)`: a reported failure holds the
/// epoch open until a later `turn/end` closes it.
pub fn observe_local_failure(activation: &Arc<Activation>, wake: Arc<dyn Fn() + Send + Sync>) -> Result<(), Failure> {
    let Some(child) = activation.agent() else { return Ok(()) };
    let weak = Arc::downgrade(activation);
    let failed_child = child.clone();
    child.on(
        AgentEvent::Error,
        Arc::new(move |_| {
            if let Some(activation) = weak.upgrade() {
                if let Some(state) = activation.local_state() {
                    state.lock().unwrap().failure_at = Some(failed_child.seq());
                }
                wake();
            }
        }),
    )
    .map(drop)?;
    let weak = Arc::downgrade(activation);
    child.on(
        AgentEvent::SessionEvent,
        Arc::new(move |event| {
            let (Some(activation), Some(event)) = (weak.upgrade(), event) else { return };
            if event["type"] != "turn/end" {
                return;
            }
            if let Some(state) = activation.local_state() {
                let mut state = state.lock().unwrap();
                if state.failure_at.is_some_and(|at| event["seq"].as_u64().unwrap_or(0) >= at) {
                    state.failure_at = None;
                }
            }
        }),
    )?;
    // Both listeners live in the child's scope and end with it.
    Ok(())
}

/// `foldLocalResult(activation, event)`.
pub fn fold_local_result(state: &mut LocalState, event: &Value) {
    if state.output_failure.is_none() {
        if let Err(error) = state.output.push(event) {
            state.output_failure = Some(Failure::Type(error));
        }
    }
    if state.work_failure.is_none() {
        if let Err(error) = fold_consumed_work_for_event(&mut state.work, event) {
            state.work_failure = Some(Failure::Type(error));
        }
    }
}

/// `captureLocalResult(activation)`: the epoch's result from the folds.
pub fn capture_local_result(activation: &Activation) -> Result<SubagentResult, Failure> {
    let Some(state) = activation.local_state() else {
        return Ok(SubagentResult::new(Vec::new(), StopReason::Error));
    };
    let state = state.lock().unwrap();
    capture_from(&state, activation.structured().as_deref())
}

/// The capture over one local state (`captureLocalResult` body): a fold
/// failure is rethrown, the output fold's first.
pub fn capture_from(state: &LocalState, structured: Option<&StructuredAttachment>) -> Result<SubagentResult, Failure> {
    if let Some(error) = &state.output_failure {
        return Err(error.clone());
    }
    if state.failure_at.is_none() {
        if let Some(error) = &state.work_failure {
            return Err(error.clone());
        }
    }
    let output = state.output.collect().unwrap_or_default();
    let stop_reason = if state.failure_at.is_none() { epoch_stop_reason(&state.work) } else { StopReason::Error };
    if let Some(structured) = structured {
        if let Some(value) = structured.captured() {
            let mut result = SubagentResult::new(output, stop_reason);
            result.structured = Some(value);
            return Ok(result);
        }
        if stop_reason == StopReason::Completed {
            return Ok(SubagentResult::new(output, StopReason::Error));
        }
    }
    Ok(SubagentResult::new(output, stop_reason))
}
