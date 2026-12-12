//! `src/held-inputs.ts`: the native `getHeldInputs`/`releaseHeldInputs` result schema,
//! the held/released reminder text, the per-Agent input owner ([`InputOwner`]) and its
//! provider registry ([`HeldInputOwners`], `CuaHeldInputs.ready`/`release`), which
//! records an unconfirmed cleanup in [`HeldInputGate`] and waits for a closing owner
//! before admitting more work. The middleware (`tools/execute` / `tools/result` /
//! `agent/pre-step` / `session/event` hooks) and the inbox notices are host integration,
//! reached through the owners' callbacks.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Condvar, Mutex, Weak};

use serde_json::Value;

use super::abort::{abort_error, AbortController, AbortSignal};
use super::native_error::NativeError;
use super::native_wire::{CleanupFn, CleanupStep, PendingCleanup};
use super::schema::{z, Issue, Schema};

/// `CuaHeldInputs.failures` (held-inputs.ts:99): after cleanup was not confirmed for an
/// Agent, every later CUA operation of that task is refused. Keyed by the caller's Agent id;
/// [`HeldInputGate::forget`] drops the entry with the Agent (the original's `WeakMap`).
pub struct HeldInputGate<K> {
    failures: Mutex<HashMap<K, NativeError>>,
}

impl<K: Eq + Hash + Clone> Default for HeldInputGate<K> {
    fn default() -> Self {
        Self {
            failures: Mutex::new(HashMap::new()),
        }
    }
}

impl<K: Eq + Hash + Clone> HeldInputGate<K> {
    /// Record an unconfirmed cleanup (the owner's `failed` callback).
    pub fn record_failure(&self, agent: &K, cause: NativeError) {
        self.lock().insert(agent.clone(), cause);
    }

    /// `ready`'s gate: refuse every operation after an unconfirmed cleanup.
    ///
    /// # Errors
    /// `INPUT_CLEANUP_UNCONFIRMED`.
    pub fn ready(&self, agent: &K) -> Result<(), NativeError> {
        if self.lock().contains_key(agent) {
            return Err(NativeError::new(
                "INPUT_CLEANUP_UNCONFIRMED",
                "CUA cleanup was not confirmed. All CUA operations are disabled for this task; inspect the desktop manually before starting a new task",
            ));
        }
        Ok(())
    }

    /// The recorded cause, if any.
    pub fn failure(&self, agent: &K) -> Option<NativeError> {
        self.lock().get(agent).cloned()
    }

    pub fn forget(&self, agent: &K) {
        self.lock().remove(agent);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<K, NativeError>> {
        self.failures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// `InputOwner.close(false)`: the connection closed before cleanup could be requested.
pub fn unconfirmed_after_close() -> NativeError {
    NativeError::new(
        "INPUT_CLEANUP_UNCONFIRMED",
        "Native connection closed before held-input cleanup was confirmed. Inspect the desktop manually before starting a new task",
    )
}

/// `heldInputs`: keys and mouse buttons the helper still holds.
pub fn held_inputs_schema() -> Schema {
    let target = || {
        vec![
            ("appHandle", z::string()),
            ("mode", z::enumeration(&["application", "window", "system"])),
        ]
    };
    let mut key = target();
    key.extend([
        ("kind", z::literal(serde_json::json!("key"))),
        ("key", z::string()),
        ("windowId", z::optional(z::string())),
    ]);
    let mut mouse = target();
    mouse.extend([
        ("kind", z::literal(serde_json::json!("mouse"))),
        ("button", z::enumeration(&["left", "right", "middle"])),
        ("windowId", z::string()),
    ]);
    z::array(z::discriminated(
        "kind",
        vec![z::object(key), z::object(mouse)],
    ))
}

/// Parse a helper reply.
///
/// # Errors
/// zod's issues.
pub fn parse_held_inputs(value: &Value) -> Result<Vec<Value>, Vec<Issue>> {
    held_inputs_schema()
        .parse(value)
        .map(|v| v.as_array().cloned().unwrap_or_default())
}

fn quote(text: &Value) -> String {
    serde_json::to_string(text).expect("string")
}

/// `renderInputs`: the system reminder for held (`released = false`) or released inputs.
pub fn render_inputs(inputs: &[Value], released: bool) -> String {
    let mut lines = vec![
        "<system-reminder>".to_owned(),
        if released {
            "CUA inputs were released during cleanup:"
        } else {
            "CUA inputs are still held:"
        }
        .to_owned(),
    ];
    for input in inputs {
        let mode = input["mode"].as_str().unwrap_or_default();
        lines.push(if input["kind"] == "key" {
            let window = input
                .get("windowId")
                .map_or(String::new(), |w| format!(", windowId {}", quote(w)));
            format!(
                "- Key {}, appHandle {}{window} ({mode} input).",
                quote(&input["key"]),
                quote(&input["appHandle"])
            )
        } else {
            format!(
                "- Mouse {}, appHandle {}, windowId {} ({mode} input).",
                input["button"].as_str().unwrap_or_default(),
                quote(&input["appHandle"]),
                quote(&input["windowId"])
            )
        });
    }
    lines.push(if released {
        "These inputs are no longer held.".to_owned()
    } else {
        "They remain pressed across programs and turns. To release them, call sendKeyEvent or toggleMouse on the same target with direction 'up' and the same input options as the down.".to_owned()
    });
    lines.push("</system-reminder>".to_owned());
    lines.join("\n")
}

/// The native connection an [`InputOwner`] tracks (`NativeClient`).
pub trait HeldInputClient: Send + Sync {
    /// `client.request(method, {}, signal)`.
    fn request(&self, method: &str, signal: &AbortSignal) -> Result<Value, NativeError>;
    /// `client.requestCleanup(method, {})`, begun: the request takes its place in the
    /// client's queue now ([`super::native_wire::NativeConnection::begin_cleanup`]).
    fn begin_cleanup(self: Arc<Self>, method: &str) -> PendingCleanup;
    /// `client.registerCleanup(cleanup)`: the client drives `cleanup(can_request)` while it
    /// is disposed and collects its failure; the returned closure unregisters it.
    ///
    /// # Errors
    /// `NATIVE_CLOSED` when the client has failed or its disposal has begun.
    fn register_cleanup(
        &self,
        cleanup: Box<CleanupFn>,
    ) -> Result<Box<dyn FnOnce() + Send>, NativeError>;
}

struct CloseJob {
    client: Option<Arc<dyn HeldInputClient>>,
    notify: bool,
    can_request: bool,
}

enum Closing {
    Open,
    Running,
    Done(Result<Vec<Value>, NativeError>),
}

struct OwnerState {
    client: Option<Arc<dyn HeldInputClient>>,
    remove_cleanup: Option<Box<dyn FnOnce() + Send>>,
    notify_session_on_release: bool,
    closing: Closing,
}

type Failed = Box<dyn Fn(&NativeError) + Send + Sync>;
type Released = Box<dyn Fn(&[Value]) + Send + Sync>;

/// `InputOwner`: one Agent's held-input ownership, shared by its operations until closed.
pub struct InputOwner {
    /// Aborted by `close`; operations combine its signal with their own.
    pub controller: AbortController,
    state: Mutex<OwnerState>,
    settled: Condvar,
    failed: Failed,
    released: Released,
}

impl InputOwner {
    fn new(failed: Failed, released: Released) -> Arc<Self> {
        Arc::new(Self {
            controller: AbortController::new(),
            state: Mutex::new(OwnerState {
                client: None,
                remove_cleanup: None,
                notify_session_on_release: false,
                closing: Closing::Open,
            }),
            settled: Condvar::new(),
            failed,
            released,
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, OwnerState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// `closing !== undefined`.
    pub fn is_closing(&self) -> bool {
        !matches!(self.lock().closing, Closing::Open)
    }

    /// `track`: follow `client` so its disposal closes this owner (and receives the
    /// close's failure).
    ///
    /// # Errors
    /// The abort reason after `close`, or the client's registration refusal.
    pub fn track(
        self: &Arc<Self>,
        client: &Arc<dyn HeldInputClient>,
        in_turn: bool,
    ) -> Result<(), NativeError> {
        self.controller.signal().throw_if_aborted()?;
        {
            let mut state = self.lock();
            state.notify_session_on_release |= in_turn;
            if state.client.is_some() {
                return Ok(());
            }
        }
        let owner: Weak<Self> = Arc::downgrade(self);
        // `async (canRequest) => { await this.close(canRequest) }`
        let remove = client.register_cleanup(Box::new(move |can_request| {
            owner.upgrade().map_or(CleanupStep::Done(Ok(())), |owner| {
                owner.close_step(can_request)
            })
        }))?;
        let mut state = self.lock();
        if !matches!(state.closing, Closing::Open) {
            // Close began (and may have settled without a client) during registration.
            drop(state);
            remove();
            return Err(self
                .controller
                .signal()
                .reason()
                .unwrap_or_else(abort_error));
        }
        if state.client.is_some() {
            drop(state);
            remove();
        } else {
            state.remove_cleanup = Some(remove);
            state.client = Some(Arc::clone(client));
        }
        Ok(())
    }

    /// `reminder`: the held-input reminder after a program, or `None` once nothing is held
    /// (the owner then stops tracking its client).
    ///
    /// # Errors
    /// The native request's failure, or `ZodError` for a malformed reply.
    pub fn reminder(&self, in_turn: bool) -> Result<Option<String>, NativeError> {
        let client = {
            let state = self.lock();
            match (&state.closing, &state.client) {
                (Closing::Open, Some(client)) => Arc::clone(client),
                _ => return Ok(None),
            }
        };
        let reply = client.request("getHeldInputs", &self.controller.signal())?;
        let inputs = parse_held_inputs(&reply).map_err(|issues| zod_error(&issues))?;
        let mut state = self.lock();
        if inputs.is_empty() {
            let remove = state.remove_cleanup.take();
            state.client = None;
            drop(state);
            if let Some(remove) = remove {
                remove();
            }
            return Ok(None);
        }
        state.notify_session_on_release |= in_turn;
        Ok(Some(render_inputs(&inputs, false)))
    }

    /// `close(canRequest)`: abort owned work and release held input once; concurrent and
    /// later callers receive the same outcome. A failure is reported through the owner's
    /// `failed` callback before it is returned.
    ///
    /// # Errors
    /// `INPUT_CLEANUP_UNCONFIRMED` without a usable connection, or the cleanup's failure.
    pub fn close(&self, can_request: bool) -> Result<Vec<Value>, NativeError> {
        match self.begin_close(can_request) {
            Some(job) => self.finish_close(job),
            None => self.outcome(),
        }
    }

    /// The synchronous part of `close`: abort, and publish `closing` (claimed by the first
    /// caller) before returning, as the original's `closing ??=` does.
    fn begin_close(&self, can_request: bool) -> Option<CloseJob> {
        self.controller.abort(abort_error());
        let mut state = self.lock();
        if !matches!(state.closing, Closing::Open) {
            return None;
        }
        state.closing = Closing::Running;
        Some(CloseJob {
            client: state.client.clone(),
            notify: state.notify_session_on_release,
            can_request,
        })
    }

    fn finish_close(&self, job: CloseJob) -> Result<Vec<Value>, NativeError> {
        let notify = job.notify;
        let outcome = match release_request(job) {
            Ok(pending) => parse_release(pending.wait()),
            Err(outcome) => outcome,
        };
        self.settle_close(notify, outcome)
    }

    /// `close` as a disposal callback's steps: the synchronous abort and claim, then the
    /// pin's `Promise.resolve().then(…)` turn before the release request is begun, then
    /// its reply. A close already claimed elsewhere is awaited.
    fn close_step(self: Arc<Self>, can_request: bool) -> CleanupStep {
        match self.begin_close(can_request) {
            Some(job) => CleanupStep::Then(Box::new(move || {
                let notify = job.notify;
                match release_request(job) {
                    Ok(pending) => CleanupStep::Await(
                        pending,
                        Box::new(move |reply| {
                            CleanupStep::Done(
                                self.settle_close(notify, parse_release(reply)).map(|_| ()),
                            )
                        }),
                    ),
                    Err(outcome) => {
                        CleanupStep::Done(self.settle_close(notify, outcome).map(|_| ()))
                    }
                }
            })),
            None => CleanupStep::Await(
                PendingCleanup::from_wait(move || self.outcome().map(Value::Array)),
                Box::new(|outcome| CleanupStep::Done(outcome.map(|_| ()))),
            ),
        }
    }

    /// Report and publish a close's outcome, then stop tracking the client.
    fn settle_close(
        &self,
        notify: bool,
        outcome: Result<Vec<Value>, NativeError>,
    ) -> Result<Vec<Value>, NativeError> {
        // The pin's `try { … released(…) } catch { failed(error); throw } finally { … }`:
        // a hook that panics becomes the close's failure, and the outcome is published
        // either way.
        let hook = |run: &dyn Fn()| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).map_err(|payload| {
                let detail = payload
                    .downcast_ref::<&str>()
                    .map(|text| (*text).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "held-input hook panicked".to_owned());
                NativeError {
                    code: "Error".into(),
                    message: detail,
                }
            })
        };
        let outcome = match outcome {
            Ok(released) if notify => match hook(&|| (self.released)(&released)) {
                Ok(()) => Ok(released),
                Err(error) => Err(error),
            },
            outcome => outcome,
        };
        let outcome = match outcome {
            Err(error) => match hook(&|| (self.failed)(&error)) {
                Ok(()) => Err(error),
                Err(thrown) => Err(thrown),
            },
            outcome => outcome,
        };
        let mut state = self.lock();
        let remove = state.remove_cleanup.take();
        state.closing = Closing::Done(outcome.clone());
        drop(state);
        self.settled.notify_all();
        if let Some(remove) = remove {
            remove();
        }
        outcome
    }

    /// Wait for a started close and return its outcome.
    fn outcome(&self) -> Result<Vec<Value>, NativeError> {
        let mut state = self.lock();
        loop {
            match &state.closing {
                Closing::Done(outcome) => return outcome.clone(),
                _ => {
                    state = self
                        .settled
                        .wait(state)
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                }
            }
        }
    }

    /// `settled`: wait for a started close; its failure was already reported.
    pub fn settled(&self) {
        let mut state = self.lock();
        while matches!(state.closing, Closing::Running) {
            state = self
                .settled
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

/// The close's `releaseHeldInputs` request, or its outcome when none is sent.
fn release_request(job: CloseJob) -> Result<PendingCleanup, Result<Vec<Value>, NativeError>> {
    match job.client {
        None => Err(Ok(Vec::new())),
        Some(_) if !job.can_request => Err(Err(unconfirmed_after_close())),
        Some(client) => Ok(client.begin_cleanup("releaseHeldInputs")),
    }
}

fn parse_release(reply: Result<Value, NativeError>) -> Result<Vec<Value>, NativeError> {
    reply.and_then(|reply| parse_held_inputs(&reply).map_err(|issues| zod_error(&issues)))
}

fn zod_error(issues: &[Issue]) -> NativeError {
    NativeError {
        code: "ZodError".into(),
        message: serde_json::to_string_pretty(&super::schema::issues_json(issues))
            .unwrap_or_default(),
    }
}

type FailureHook<K> = Arc<dyn Fn(&K, &NativeError) + Send + Sync>;
type ReleaseHook<K> = Arc<dyn Fn(&K, &[Value]) + Send + Sync>;

/// `CuaHeldInputs`: one provider's input owners by Agent. `on_failed` is the Host's
/// logger/`agent/error` report and `on_released` its inbox notice (`cua-inputs-released`).
pub struct HeldInputOwners<K> {
    owners: Mutex<HashMap<K, Arc<InputOwner>>>,
    gate: Arc<HeldInputGate<K>>,
    on_failed: FailureHook<K>,
    on_released: ReleaseHook<K>,
}

impl<K: Eq + Hash + Clone + Send + Sync + 'static> HeldInputOwners<K> {
    pub fn new(on_failed: FailureHook<K>, on_released: ReleaseHook<K>) -> Self {
        Self {
            owners: Mutex::new(HashMap::new()),
            gate: Arc::new(HeldInputGate::default()),
            on_failed,
            on_released,
        }
    }

    /// The failure gate shared with the owners' `failed` callbacks.
    pub fn gate(&self) -> &HeldInputGate<K> {
        &self.gate
    }

    fn owner(&self, agent: &K) -> Option<Arc<InputOwner>> {
        self.owners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(agent)
            .cloned()
    }

    /// `ready`: wait for a closing owner, refuse after an unconfirmed cleanup, and return
    /// the Agent's open owner or a new one. The return, wait or replace decision is made
    /// from one observation of the owner's `closing` state, taken and held under the
    /// owner's mutex (inside the registry lock), so a concurrent `close` cannot start
    /// between the check and the decision; a replacement is installed only after the
    /// previous owner's cleanup is `Done` and the failure gate has passed.
    ///
    /// # Errors
    /// `INPUT_CLEANUP_UNCONFIRMED`.
    pub fn ready(&self, agent: &K) -> Result<Arc<InputOwner>, NativeError> {
        loop {
            let mut owners = self
                .owners
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let current = owners.get(agent).cloned();
            if let Some(current) = current {
                let state = current.lock();
                #[cfg(test)]
                tests::observed_hook(&current);
                match state.closing {
                    Closing::Running => {
                        drop(state);
                        drop(owners);
                        current.settled();
                        continue;
                    }
                    Closing::Open => {
                        self.gate.ready(agent)?;
                        drop(state);
                        return Ok(current);
                    }
                    Closing::Done(_) => {}
                }
            }
            self.gate.ready(agent)?;
            let (gate, on_failed, failing) = (
                Arc::clone(&self.gate),
                Arc::clone(&self.on_failed),
                agent.clone(),
            );
            let (on_released, releasing) = (Arc::clone(&self.on_released), agent.clone());
            let owner = InputOwner::new(
                Box::new(move |error| {
                    gate.record_failure(&failing, error.clone());
                    on_failed(&failing, error);
                }),
                Box::new(move |inputs| on_released(&releasing, inputs)),
            );
            owners.insert(agent.clone(), Arc::clone(&owner));
            return Ok(owner);
        }
    }

    /// `release`: close the Agent's owner with an independent native cleanup request.
    ///
    /// # Errors
    /// The owner's unconfirmed cleanup.
    pub fn release(&self, agent: &K) -> Result<(), NativeError> {
        match self.owner(agent) {
            Some(owner) => owner.close(true).map(|_| ()),
            None => Ok(()),
        }
    }

    /// `stop`: close in the background; the owner reports its own failure.
    pub fn stop(&self, agent: &K) {
        if let Some(owner) = self.owner(agent) {
            // `closing` is published before `stop` returns; only the request runs later.
            if let Some(job) = owner.begin_close(true) {
                std::thread::spawn(move || {
                    let _ = owner.finish_close(job);
                });
            }
        }
    }

    /// Drop the Agent's owner and failure (the original's `WeakMap` entries).
    pub fn forget(&self, agent: &K) {
        self.owners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(agent);
        self.gate.forget(agent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    type ObservedHook = Box<dyn FnMut(&Arc<InputOwner>)>;
    thread_local! {
        static OBSERVED: std::cell::RefCell<Option<ObservedHook>> =
            std::cell::RefCell::new(None);
    }
    /// Test-only point inside `ready`, right after it observed the owner's state.
    pub(super) fn observed_hook(owner: &Arc<InputOwner>) {
        OBSERVED.with(|hook| {
            if let Some(hook) = hook.borrow_mut().as_mut() {
                hook(owner);
            }
        });
    }

    #[test]
    fn disables_task_input_after_unconfirmed_cleanup() {
        let gate = HeldInputGate::default();
        assert!(gate.ready(&1).is_ok());
        gate.record_failure(&1, unconfirmed_after_close());
        assert_eq!(
            gate.ready(&1).unwrap_err().code,
            "INPUT_CLEANUP_UNCONFIRMED"
        );
        assert!(gate.ready(&2).is_ok());
        gate.forget(&1);
        assert!(gate.ready(&1).is_ok());
    }

    #[test]
    fn parses_and_renders_held_inputs() {
        let inputs = parse_held_inputs(&json!([
            {"kind": "key", "key": "Shift\"", "appHandle": "a", "mode": "system"},
            {"kind": "mouse", "button": "left", "appHandle": "a", "windowId": "7", "mode": "window"},
        ]))
        .unwrap();
        assert_eq!(
            render_inputs(&inputs, false),
            "<system-reminder>\nCUA inputs are still held:\n- Key \"Shift\\\"\", appHandle \"a\" (system input).\n- Mouse left, appHandle \"a\", windowId \"7\" (window input).\nThey remain pressed across programs and turns. To release them, call sendKeyEvent or toggleMouse on the same target with direction 'up' and the same input options as the down.\n</system-reminder>"
        );
        assert!(render_inputs(&[], true)
            .ends_with("These inputs are no longer held.\n</system-reminder>"));
        assert!(parse_held_inputs(
            &json!([{"kind": "mouse", "button": "left", "appHandle": "a", "mode": "window"}])
        )
        .is_err());
    }

    struct FakeClient {
        cleanup: Mutex<Vec<Result<Value, NativeError>>>,
        cleanups: std::sync::atomic::AtomicUsize,
        entered: std::sync::mpsc::SyncSender<()>,
        proceed: Mutex<std::sync::mpsc::Receiver<()>>,
        registered: Mutex<Option<Box<CleanupFn>>>,
        closing: std::sync::atomic::AtomicBool,
    }
    type Gates = (std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<()>);
    fn fake(cleanup: Vec<Result<Value, NativeError>>) -> (Arc<FakeClient>, Gates) {
        let (entered, entered_rx) = std::sync::mpsc::sync_channel(4);
        let (proceed_tx, proceed) = std::sync::mpsc::channel();
        (
            Arc::new(FakeClient {
                cleanup: Mutex::new(cleanup),
                cleanups: std::sync::atomic::AtomicUsize::new(0),
                entered,
                proceed: Mutex::new(proceed),
                registered: Mutex::new(None),
                closing: std::sync::atomic::AtomicBool::new(false),
            }),
            (entered_rx, proceed_tx),
        )
    }
    impl FakeClient {
        /// `NativeClient.dispose`'s cleanup phase: await the callback and collect its failure.
        fn dispose(&self) -> Result<(), NativeError> {
            self.closing
                .store(true, std::sync::atomic::Ordering::SeqCst);
            let cleanup = self.registered.lock().unwrap().take();
            cleanup.map_or(Ok(()), |cleanup| cleanup(true).drive())
        }
    }
    impl HeldInputClient for FakeClient {
        fn request(&self, _: &str, _: &AbortSignal) -> Result<Value, NativeError> {
            Ok(json!([{"kind": "key", "key": "a", "appHandle": "h", "mode": "system"}]))
        }
        fn begin_cleanup(self: Arc<Self>, method: &str) -> PendingCleanup {
            assert_eq!(method, "releaseHeldInputs");
            self.cleanups
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let _ = self.entered.send(());
            PendingCleanup::from_wait(move || {
                let _ = self.proceed.lock().unwrap().recv();
                self.cleanup.lock().unwrap().remove(0)
            })
        }
        fn register_cleanup(
            &self,
            cleanup: Box<CleanupFn>,
        ) -> Result<Box<dyn FnOnce() + Send>, NativeError> {
            if self.closing.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(NativeError::new(
                    "NATIVE_CLOSED",
                    "Cannot register cleanup on a closing helper",
                ));
            }
            *self.registered.lock().unwrap() = Some(cleanup);
            Ok(Box::new(|| {}))
        }
    }

    // held-inputs.ts:99: an unconfirmed cleanup is recorded and reported once, `ready`
    // waits for the closing owner, and every later operation of the task is refused.
    #[test]
    fn records_unconfirmed_cleanup_and_waits_for_closing_owners() {
        let failures = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&failures);
        let owners = Arc::new(HeldInputOwners::<u32>::new(
            Arc::new(move |agent, error| seen.lock().unwrap().push((*agent, error.code.clone()))),
            Arc::new(|_, _| {}),
        ));
        let (fake_client, (entered_rx, proceed_tx)) =
            fake(vec![Err(NativeError::new("INPUT_STUCK", "m"))]);
        let client: Arc<dyn HeldInputClient> = fake_client;
        let owner = owners.ready(&1).unwrap();
        owner.track(&client, true).unwrap();
        assert!(owner.reminder(true).unwrap().unwrap().contains("Key \"a\""));
        let closing = {
            let owners = Arc::clone(&owners);
            std::thread::spawn(move || owners.release(&1))
        };
        entered_rx.recv().unwrap();
        assert!(owner.controller.signal().aborted());
        let waiting = {
            let owners = Arc::clone(&owners);
            std::thread::spawn(move || owners.ready(&1).map(|_| ()))
        };
        let joined = {
            let owner = Arc::clone(&owner);
            std::thread::spawn(move || owner.close(true))
        };
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(!waiting.is_finished(), "ready waits for the closing owner");
        proceed_tx.send(()).unwrap();
        assert_eq!(closing.join().unwrap().unwrap_err().code, "INPUT_STUCK");
        assert_eq!(joined.join().unwrap().unwrap_err().code, "INPUT_STUCK");
        assert_eq!(
            waiting.join().unwrap().unwrap_err().code,
            "INPUT_CLEANUP_UNCONFIRMED"
        );
        assert_eq!(*failures.lock().unwrap(), [(1, "INPUT_STUCK".to_owned())]);
        assert_eq!(owners.gate().failure(&1).unwrap().code, "INPUT_STUCK");
        assert!(
            owner.track(&client, false).is_err(),
            "a closed owner refuses tracking"
        );
        assert!(owners.ready(&2).is_ok());
    }

    // Codex b4: `stop` publishes `closing` before it returns, so `ready` waits for the
    // outstanding cleanup instead of installing a new owner; the client's disposal receives
    // the close's failure; a closing client refuses registration.
    #[test]
    fn stop_publishes_closing_and_disposal_collects_the_failure() {
        let owners = Arc::new(HeldInputOwners::<u32>::new(
            Arc::new(|_, _| {}),
            Arc::new(|_, _| {}),
        ));
        let (fake_client, (entered_rx, proceed_tx)) = fake(vec![
            Ok(json!([])),
            Err(NativeError::new("INPUT_STUCK", "m")),
        ]);
        let client: Arc<dyn HeldInputClient> = Arc::clone(&fake_client) as _;
        let owner = owners.ready(&1).unwrap();
        owner.track(&client, false).unwrap();
        owners.stop(&1);
        assert!(
            owner.is_closing(),
            "closing is published before stop returns"
        );
        let admitted = {
            let owners = Arc::clone(&owners);
            std::thread::spawn(move || owners.ready(&1))
        };
        entered_rx.recv().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert!(!admitted.is_finished(), "admission waits for the cleanup");
        proceed_tx.send(()).unwrap();
        let next = admitted.join().unwrap().unwrap();
        assert!(!Arc::ptr_eq(&next, &owner));

        next.track(&client, false).unwrap();
        let disposing = {
            let fake_client = Arc::clone(&fake_client);
            std::thread::spawn(move || fake_client.dispose())
        };
        entered_rx.recv().unwrap();
        proceed_tx.send(()).unwrap();
        assert_eq!(disposing.join().unwrap().unwrap_err().code, "INPUT_STUCK");
        let late = owners.ready(&2).unwrap();
        assert_eq!(
            late.track(&client, false).unwrap_err().code,
            "NATIVE_CLOSED"
        );
    }

    // Codex b5: a close that starts while `ready` is deciding cannot make it install a
    // replacement while `releaseHeldInputs` is outstanding. The hook starts `close` on
    // another thread right after `ready` observed `Open`; that close waits for the
    // decision, so `ready` returns the open owner and the next `ready` waits for the
    // cleanup before replacing it.
    #[test]
    fn a_close_racing_admission_never_overlaps_a_replacement() {
        let owners = Arc::new(HeldInputOwners::<u32>::new(
            Arc::new(|_, _| {}),
            Arc::new(|_, _| {}),
        ));
        let (fake_client, (entered_rx, proceed_tx)) = fake(vec![Ok(json!([]))]);
        let client: Arc<dyn HeldInputClient> = fake_client;
        let owner = owners.ready(&1).unwrap();
        owner.track(&client, false).unwrap();
        let closer = Arc::new(Mutex::new(None));
        let slot = Arc::clone(&closer);
        OBSERVED.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move |observed: &Arc<InputOwner>| {
                let observed = Arc::clone(observed);
                *slot.lock().unwrap() = Some(std::thread::spawn(move || observed.close(true)));
                // Give the close every chance to slip in before the decision.
                std::thread::sleep(std::time::Duration::from_millis(50));
            }));
        });
        let admitted = owners.ready(&1).unwrap();
        OBSERVED.with(|hook| *hook.borrow_mut() = None);
        assert!(Arc::ptr_eq(&admitted, &owner), "ready decided on Open");
        entered_rx.recv().unwrap();
        assert!(owner.is_closing());
        let next = {
            let owners = Arc::clone(&owners);
            std::thread::spawn(move || owners.ready(&1))
        };
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert!(
            !next.is_finished(),
            "no replacement while the release is outstanding"
        );
        proceed_tx.send(()).unwrap();
        let closer = closer.lock().unwrap().take().unwrap();
        assert_eq!(closer.join().unwrap().unwrap(), Vec::<Value>::new());
        let next = next.join().unwrap().unwrap();
        assert!(!Arc::ptr_eq(&next, &owner));
        assert!(owner.is_closing());
    }

    // Codex b8: a panicking failure hook still publishes the close's outcome and wakes
    // admission (the pin's `finally`); the close fails with the hook's error.
    #[test]
    fn a_panicking_hook_still_settles_the_close() {
        let owners = Arc::new(HeldInputOwners::<u32>::new(
            Arc::new(|_, _| panic!("failure hook broke")),
            Arc::new(|_, _| {}),
        ));
        let (fake_client, (entered_rx, proceed_tx)) =
            fake(vec![Err(NativeError::new("INPUT_STUCK", "m"))]);
        let client: Arc<dyn HeldInputClient> = fake_client;
        let owner = owners.ready(&1).unwrap();
        owner.track(&client, false).unwrap();
        let closing = {
            let owner = Arc::clone(&owner);
            std::thread::spawn(move || owner.close(true))
        };
        entered_rx.recv().unwrap();
        proceed_tx.send(()).unwrap();
        let error = closing.join().unwrap().unwrap_err();
        assert_eq!(error.message, "failure hook broke");
        let (done, admitted) = std::sync::mpsc::channel();
        {
            let owners = Arc::clone(&owners);
            std::thread::spawn(move || {
                let _ = done.send(owners.ready(&1).map(|_| ()));
            });
        }
        let admitted = admitted
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("ready does not wait on a stuck owner");
        assert_eq!(admitted.unwrap_err().code, "INPUT_CLEANUP_UNCONFIRMED");
    }
}
