//! `WebhookRuntime` (`src/index.ts`): rule registration, dispatch that invokes the rule callbacks
//! and starts Sessions from their results, and abort-and-drain disposal. Each invocation runs on
//! its own thread, as each JS invocation runs on its own promise chain after `dispatch` returns.

use super::{
    blank, check_delivery, invocation_label, resolve_request, ResolvedSessionRequest,
    VerifiedWebhookDelivery,
};
use crate::experimental::hook_protocol::Completion;
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// A cancellation signal with a reason (`AbortSignal`).
#[derive(Clone, Debug, Default)]
pub struct AbortSignal(Arc<Mutex<Option<String>>>);

impl AbortSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn abort(&self, reason: &str) {
        let mut slot = self.0.lock().expect("signal lock");
        if slot.is_none() {
            *slot = Some(reason.to_string());
        }
    }

    pub fn aborted(&self) -> bool {
        self.0.lock().expect("signal lock").is_some()
    }

    /// The abort reason's message.
    pub fn reason(&self) -> Option<String> {
        self.0.lock().expect("signal lock").clone()
    }

    /// `signal.throwIfAborted()`.
    pub fn throw_if_aborted(&self) -> Result<(), String> {
        match self.reason() {
            Some(reason) => Err(reason),
            None => Ok(()),
        }
    }
}

/// A rule's `run(delivery, signal)`: `Ok(None)` handles the delivery without a Session; `Ok(Some(request))` is an
/// unvalidated Session request; `Err` is the thrown error's chain.
pub type RuleRun = Arc<
    dyn Fn(&VerifiedWebhookDelivery, &AbortSignal) -> Result<Option<Value>, String> + Send + Sync,
>;

/// The services `createWebhookSession` uses, injected by the host.
pub trait SessionStarter: Send + Sync {
    /// `ctx.agentDefaultModel.currentSelection()`.
    fn default_model(&self) -> Value;

    /// `path.isAbsolute` of the host.
    fn is_absolute(&self, path: &str) -> bool {
        crate::experimental::environment_local::is_absolute(path)
    }

    /// The Session creation steps after resolution ([`super::session_steps`]), checking `signal` between them.
    fn create_session(
        &self,
        delivery: &VerifiedWebhookDelivery,
        rule_id: &str,
        request: &ResolvedSessionRequest,
        signal: &AbortSignal,
    ) -> Result<(), String>;
}

/// The level of a runtime log line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Warn,
}

type Logger = Arc<dyn Fn(LogLevel, &str) + Send + Sync>;

struct Registration {
    id: String,
    kind: String,
    run: RuleRun,
    signal: AbortSignal,
    active: Arc<Completion>,
}

#[derive(Default)]
struct State {
    rules: Vec<Arc<Registration>>,
    /// Registrations removed but possibly still running, so a repeated or concurrent disposer waits for them too.
    retired: Vec<Arc<Registration>>,
    closing: bool,
}

/// The disposer `register` returns, bound to that registration (not to its id): it hides the rule, aborts its
/// signal with `webhook rule "<id>" was disposed` and waits until its active invocations settle. It is memoised: a
/// repeated or concurrent call waits for the same invocations, and it never touches a later rule that reuses the id.
#[derive(Clone)]
pub struct RuleDisposer {
    state: Arc<Mutex<State>>,
    registration: Arc<Registration>,
}

impl std::fmt::Debug for RuleDisposer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RuleDisposer")
            .field(&self.registration.id)
            .finish()
    }
}

impl RuleDisposer {
    pub fn dispose(&self) {
        {
            let mut state = self.state.lock().expect("runtime lock");
            if let Some(index) = state
                .rules
                .iter()
                .position(|r| Arc::ptr_eq(r, &self.registration))
            {
                let registration = state.rules.remove(index);
                state.retired.push(registration);
            }
        }
        WebhookRuntime::abort(&self.registration);
        self.registration.active.wait();
        WebhookRuntime::prune(&self.state);
    }
}

/// `WebhookRuntime`.
pub struct WebhookRuntime {
    state: Arc<Mutex<State>>,
    starter: Arc<dyn SessionStarter>,
    logger: Logger,
}

impl WebhookRuntime {
    pub fn new(
        starter: Arc<dyn SessionStarter>,
        logger: impl Fn(LogLevel, &str) + Send + Sync + 'static,
    ) -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            starter,
            logger: Arc::new(logger),
        }
    }

    /// `register(rule)`, returning the registration's disposer.
    pub fn register(&self, id: &str, kind: &str, run: RuleRun) -> Result<RuleDisposer, String> {
        let mut state = self.state.lock().expect("runtime lock");
        if state.closing {
            return Err("webhook runtime is closing".into());
        }
        if blank(id) {
            return Err("webhook rule id must be a non-empty string".into());
        }
        if blank(kind) {
            return Err(format!(
                "webhook rule \"{id}\" kind must be a non-empty string"
            ));
        }
        if state.rules.iter().any(|r| r.id == id) {
            return Err(format!("webhook rule \"{id}\" is already registered"));
        }
        let registration = Arc::new(Registration {
            id: id.to_string(),
            kind: kind.to_string(),
            run,
            signal: AbortSignal::new(),
            active: Arc::new(Completion::default()),
        });
        state.rules.push(Arc::clone(&registration));
        Ok(RuleDisposer {
            state: Arc::clone(&self.state),
            registration,
        })
    }

    /// The ids of the registered rules, in registration order.
    pub fn rule_ids(&self) -> Vec<String> {
        let state = self.state.lock().expect("runtime lock");
        state.rules.iter().map(|r| r.id.clone()).collect()
    }

    /// `dispatch(delivery)`: validate the delivery, then start one invocation of every rule of its kind, in
    /// registration order, and return without waiting for them.
    pub fn dispatch(&self, delivery: &VerifiedWebhookDelivery) -> Result<(), String> {
        let rules = {
            let state = self.state.lock().expect("runtime lock");
            if state.closing {
                return Err("webhook runtime is closing".into());
            }
            state.rules.clone()
        };
        check_delivery(delivery)?;
        for registration in rules.into_iter().filter(|r| r.kind == delivery.kind) {
            self.start_invocation(registration, delivery.clone());
        }
        Ok(())
    }

    fn start_invocation(&self, registration: Arc<Registration>, delivery: VerifiedWebhookDelivery) {
        // The abort check, the count and the thread start happen under the completion lock, which `abort` also
        // takes: an invocation either starts before teardown and is awaited, or never starts.
        let active = Arc::clone(&registration.active);
        let mut count = active.lock();
        if registration.signal.aborted() {
            return;
        }
        let guard = active.enter(&mut count);
        let starter = Arc::clone(&self.starter);
        let logger = Arc::clone(&self.logger);
        std::thread::spawn(move || {
            let _guard = guard;
            let signal = &registration.signal;
            let outcome = (|| -> Result<(), String> {
                signal.throw_if_aborted()?;
                let request = (registration.run)(&delivery, signal)?;
                signal.throw_if_aborted()?;
                if let Some(request) = request {
                    let resolved = resolve_request(&request, |p| starter.is_absolute(p), &|| {
                        starter.default_model()
                    })?;
                    starter.create_session(&delivery, &registration.id, &resolved, signal)?;
                }
                Ok(())
            })();
            if let Err(error) = outcome {
                let invocation = invocation_label(&delivery, &registration.id);
                if signal.aborted() {
                    logger(
                        LogLevel::Debug,
                        &format!("{invocation} stopped after disposal: {error}"),
                    );
                } else {
                    logger(LogLevel::Warn, &format!("{invocation} failed: {error}"));
                }
            }
        });
    }

    fn abort(registration: &Registration) {
        let _count = registration.active.lock();
        registration.signal.abort(&format!(
            "webhook rule \"{}\" was disposed",
            registration.id
        ));
    }

    /// Forget retired registrations whose invocations have all settled.
    fn prune(state: &Mutex<State>) {
        let mut state = state.lock().expect("runtime lock");
        state.retired.retain(|r| r.active.running() > 0);
    }

    /// Service disposal: refuse later registrations and dispatches, then dispose every registration.
    pub fn dispose(&self) {
        let rules = {
            let mut state = self.state.lock().expect("runtime lock");
            state.closing = true;
            let removed = std::mem::take(&mut state.rules);
            state.retired.extend(removed.iter().cloned());
            state.retired.clone()
        };
        // Abort every rule before waiting for any, so a slow rule cannot keep the others running.
        for registration in &rules {
            Self::abort(registration);
        }
        for registration in &rules {
            registration.active.wait();
        }
        Self::prune(&self.state);
    }

    /// Wait for every invocation started so far (for hosts and tests that need settled effects).
    pub fn settle(&self) {
        let rules = {
            let state = self.state.lock().expect("runtime lock");
            let mut rules = state.rules.clone();
            rules.extend(state.retired.iter().cloned());
            rules
        };
        for registration in rules {
            registration.active.wait();
        }
    }
}
