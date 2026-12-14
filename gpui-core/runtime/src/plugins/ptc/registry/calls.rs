//! Cancellation and settlement of complete PTC calls, including nested
//! tools (`ptc-calls.ts` `PtcCalls`): recovery is serialized with complete
//! calls of the same Session, a committed sandbox-mode change aborts calls
//! admitted under another mode, and disposal aborts and awaits every call.
use crate::plugin_host::registries::agents::SessionEvent;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::permissions::sandbox::SandboxMode;
use crate::plugins::ptc::node::policy::Latch;
use crate::plugins::shell::signal::{AbortController, AbortReason, AbortSignal};
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Why [`PtcCalls::run`] refused to admit a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `CodeRunFailedError` with this message and code.
    Failed { message: String, code: &'static str },
    /// The caller's signal fired while waiting (`signal.throwIfAborted()`).
    Aborted,
}

struct Call {
    id: u64,
    mode: Option<SandboxMode>,
    controller: AbortController,
    signal: AbortSignal,
    done: Latch<()>,
}

struct Reset {
    done: Latch<Result<(), String>>,
    settled: AtomicBool,
}

#[derive(Default)]
struct State {
    calls: HashMap<String, Vec<Arc<Call>>>,
    resets: HashMap<String, Arc<Reset>>,
}

/// One registry's call coordination.
#[derive(Default)]
pub struct PtcCalls {
    state: Mutex<State>,
    disposed: AtomicBool,
    next: AtomicU64,
}

impl PtcCalls {
    /// Observe policy changes and dispose with the registry's fiber.
    pub fn mount(ctx: &Context) -> Result<Arc<Self>, String> {
        let calls = Arc::new(Self::default());
        let observer = calls.clone();
        ctx.on::<SessionEvent>(Arc::new(move |session: &AgentRef, event: &Value| {
            if event["type"] != "sandbox/mode" {
                return;
            }
            let mode = event["data"]["mode"].as_str().and_then(SandboxMode::parse);
            for call in observer.session_calls(&session.id()) {
                if call.mode.is_some() && call.mode != mode {
                    call.controller.abort(AbortReason::Other("Error: sandbox mode changed".into()));
                }
            }
        }))?;
        let disposer = calls.clone();
        ctx.effect_async(move || disposer.dispose())?;
        Ok(calls)
    }

    fn session_calls(&self, session: &str) -> Vec<Arc<Call>> {
        self.state.lock().unwrap().calls.get(session).cloned().unwrap_or_default()
    }

    fn dispose(self: Arc<Self>) -> BoxFuture<'static, ()> {
        self.disposed.store(true, Ordering::SeqCst);
        let (calls, resets): (Vec<Arc<Call>>, Vec<Arc<Reset>>) = {
            let state = self.state.lock().unwrap();
            (state.calls.values().flatten().cloned().collect(), state.resets.values().cloned().collect())
        };
        for call in &calls {
            call.controller.abort(AbortReason::Other("Error: PTC tool registry disposed".into()));
        }
        Box::pin(async move {
            // Reset callers report release failures; disposal still waits for every call.
            for call in calls {
                call.done.wait().await;
            }
            for reset in resets {
                let _ = reset.done.wait().await;
            }
        })
    }

    /// `run(sessionId, signal, mode, run)`: await canceled predecessors and
    /// a pending reset before resolving authority and admitting the call.
    /// `run` receives the call's signal (the caller's, fused with this
    /// registry's cancellation).
    pub async fn run<T, F, Fut>(
        &self,
        session: &str,
        signal: &AbortSignal,
        mode: impl FnOnce() -> Option<SandboxMode>,
        run: F,
    ) -> Result<T, Refusal>
    where
        F: FnOnce(AbortSignal) -> Fut,
        Fut: Future<Output = T>,
    {
        loop {
            let reset = self.state.lock().unwrap().resets.get(session).cloned();
            if let Some(reset) = reset {
                if let Err(error) = reset.done.wait().await {
                    return Err(Refusal::Failed {
                        message: format!(
                            "Program environment unavailable: {error}. Ask the host to reset it before running more code."
                        ),
                        code: "CODE_RUN_FAILED",
                    });
                }
                // A settled reset removes itself before resolving.
                continue;
            }
            let pending: Vec<Arc<Call>> =
                self.session_calls(session).into_iter().filter(|call| call.signal.aborted()).collect();
            if pending.is_empty() {
                break;
            }
            for call in pending {
                call.done.wait().await;
            }
        }
        if signal.aborted() {
            return Err(Refusal::Aborted);
        }
        if self.disposed.load(Ordering::SeqCst) {
            return Err(Refusal::Failed { message: "PTC tool registry disposed".into(), code: "CODE_RUN_UNAVAILABLE" });
        }
        let controller = AbortController::new();
        let current = AbortSignal::any(vec![signal.clone(), controller.signal()]);
        let call = Arc::new(Call {
            id: self.next.fetch_add(1, Ordering::Relaxed),
            mode: mode(),
            controller,
            signal: current.clone(),
            done: Latch::new(),
        });
        self.state.lock().unwrap().calls.entry(session.to_owned()).or_default().push(call.clone());
        struct Finish<'a>(&'a PtcCalls, &'a str, Arc<Call>);
        impl Drop for Finish<'_> {
            fn drop(&mut self) {
                let mut state = self.0.state.lock().unwrap();
                if let Some(calls) = state.calls.get_mut(self.1) {
                    calls.retain(|call| call.id != self.2.id);
                    if calls.is_empty() {
                        state.calls.remove(self.1);
                    }
                }
                drop(state);
                self.2.done.set(());
            }
        }
        let _finish = Finish(self, session, call);
        Ok(run(current).await)
    }

    /// `reset(sessionId, release, notify)`: cancel the Session's calls and
    /// release its environment independently of program cooperation. A
    /// failed release blocks new calls until a later reset succeeds;
    /// concurrent resets share one completion. `release` starts only for an
    /// admitted reset, after its calls were aborted.
    pub fn reset(
        self: &Arc<Self>,
        session: &str,
        release: Box<dyn FnOnce() -> BoxFuture<'static, Result<(), String>> + Send>,
        notify: Option<Box<dyn FnOnce() -> Result<(), String> + Send>>,
    ) -> BoxFuture<'static, Result<(), String>> {
        if self.disposed.load(Ordering::SeqCst) {
            return Box::pin(async { Err("PTC tool registry disposed".to_owned()) });
        }
        let mut state = self.state.lock().unwrap();
        if let Some(previous) = state.resets.get(session).filter(|reset| !reset.settled.load(Ordering::SeqCst)).cloned() {
            return Box::pin(async move { previous.done.wait().await });
        }
        let reset = Arc::new(Reset { done: Latch::new(), settled: AtomicBool::new(false) });
        state.resets.insert(session.to_owned(), reset.clone());
        let calls = state.calls.get(session).cloned().unwrap_or_default();
        drop(state);
        for call in &calls {
            call.controller.abort(AbortReason::Other("Error: PTC environment reset".into()));
        }
        let this = self.clone();
        let session = session.to_owned();
        let task = reset.clone();
        tokio::spawn(async move {
            // Started once this reset is admitted and its calls were aborted.
            let released = release().await;
            for call in calls {
                call.done.wait().await;
            }
            let outcome = released.and_then(|()| notify.map_or(Ok(()), |notify| notify()));
            task.settled.store(true, Ordering::SeqCst);
            if outcome.is_ok() {
                let mut state = this.state.lock().unwrap();
                if state.resets.get(&session).is_some_and(|current| Arc::ptr_eq(current, &task)) {
                    state.resets.remove(&session);
                }
            }
            task.done.set(outcome);
        });
        Box::pin(async move { reset.done.wait().await })
    }
}
