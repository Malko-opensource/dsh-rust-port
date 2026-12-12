import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/hook_protocol/mod.rs'; s=open(p).read()
a=s.index("/// `createDetachedRuns`: runs that outlive their hook point")
b=s.index("#[cfg(test)]\nmod tests;")
s=s[:a]+'''/// A count of running work with a shared completion: every waiter returns once the count reaches zero, however
/// many wait at once.
#[derive(Default)]
pub struct Completion {
    count: Mutex<usize>,
    settled: std::sync::Condvar,
}

/// Decrements its [`Completion`] when the work ends, by return or by panic.
pub struct CompletionGuard(Arc<Completion>);

impl Drop for CompletionGuard {
    fn drop(&mut self) {
        let mut count = self.0.count.lock().unwrap_or_else(|e| e.into_inner());
        *count -= 1;
        if *count == 0 {
            self.0.settled.notify_all();
        }
    }
}

impl Completion {
    /// Count one more running piece of work. Call with [`Completion::lock`] held when the start must be atomic
    /// with a check.
    pub fn enter(self: &Arc<Self>, count: &mut usize) -> CompletionGuard {
        *count += 1;
        CompletionGuard(Arc::clone(self))
    }

    pub fn lock(&self) -> std::sync::MutexGuard<'_, usize> {
        self.count.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Wait until nothing is running.
    pub fn wait(&self) {
        let mut count = self.lock();
        while *count > 0 {
            count = self
                .settled
                .wait(count)
                .unwrap_or_else(|e| e.into_inner());
        }
    }

    pub fn running(&self) -> usize {
        *self.lock()
    }
}

/// `createDetachedRuns`: runs that outlive their hook point, aborted and awaited on `drain`.
#[derive(Clone, Default)]
pub struct DetachedRuns {
    pub signal: AbortSignal,
    inflight: Arc<Completion>,
}

impl DetachedRuns {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start `run` on its own thread and track it until it settles.
    /// Counting and thread start happen under the completion lock, so a concurrent `drain` either waits for the run
    /// or finished before it started (and then the run starts with the signal already aborted).
    pub fn track(&self, run: impl FnOnce() + Send + 'static) {
        let mut count = self.inflight.lock();
        let guard = self.inflight.enter(&mut count);
        std::thread::spawn(move || {
            let _guard = guard;
            run();
        });
    }

    /// Abort with "hook bridge disposed" and wait for every tracked run, including runs tracked meanwhile. Every
    /// concurrent caller waits for the same completion.
    pub fn drain(&self) {
        self.signal.abort(DETACHED_ABORT_REASON);
        self.inflight.wait();
    }

    pub fn inflight(&self) -> usize {
        self.inflight.running()
    }
}

'''+s[b:]
open(p,'w').write(s)

p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/webhook/runtime.rs'; s=open(p).read()
s=s.replace("""use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
""","""use crate::experimental::hook_protocol::Completion;
use serde_json::Value;
use std::sync::{Arc, Mutex};
""")
s=s.replace("""    signal: AbortSignal,
    active: Arc<Mutex<Vec<JoinHandle<()>>>>,
}

#[derive(Default)]
struct State {
    rules: Vec<Arc<Registration>>,
    closing: bool,
}""","""    signal: AbortSignal,
    active: Arc<Completion>,
}

#[derive(Default)]
struct State {
    rules: Vec<Arc<Registration>>,
    /// Registrations removed but possibly still running, so a repeated or concurrent disposer waits for them too.
    retired: Vec<Arc<Registration>>,
    closing: bool,
}""")
s=s.replace("""            signal: AbortSignal::new(),
            active: Arc::new(Mutex::new(Vec::new())),
        }));""","""            signal: AbortSignal::new(),
            active: Arc::new(Completion::default()),
        }));""")
s=s.replace("""        // The abort check, the thread start and its registration happen under the `active` lock, which `abort`
        // also takes: an invocation either starts before teardown and is joined, or never starts.
        let active = Arc::clone(&registration.active);
        let mut active = active.lock().expect("active lock");
        if registration.signal.aborted() {
            return;
        }
        let starter = Arc::clone(&self.starter);
        let logger = Arc::clone(&self.logger);
        let handle = std::thread::spawn(move || {
            let signal = &registration.signal;""","""        // The abort check, the count and the thread start happen under the completion lock, which `abort` also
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
            let signal = &registration.signal;""")
s=s.replace("""                    logger(LogLevel::Warn, &format!("{invocation} failed: {error}"));
                }
            }
        });
        active.push(handle);
    }""","""                    logger(LogLevel::Warn, &format!("{invocation} failed: {error}"));
                }
            }
        });
    }""")
a=s.index("    /// The registration disposer: stop routing to the rule")
b=s.index("    /// Service disposal:")
s=s[:a]+'''    /// The registration disposer: stop routing to the rule, abort its signal with
    /// `webhook rule "<id>" was disposed`, and wait until its active invocations settle. Disposal is memoised per
    /// registration: a repeated or concurrent call for the same rule waits for the same invocations.
    pub fn unregister(&self, id: &str) {
        let registration = {
            let mut state = self.state.lock().expect("runtime lock");
            match state.rules.iter().position(|r| r.id == id) {
                Some(index) => {
                    let registration = state.rules.remove(index);
                    state.retired.push(Arc::clone(&registration));
                    registration
                }
                None => match state.retired.iter().rev().find(|r| r.id == id) {
                    Some(registration) => Arc::clone(registration),
                    None => return,
                },
            }
        };
        Self::abort(&registration);
        registration.active.wait();
        self.prune();
    }

    fn abort(registration: &Registration) {
        let _count = registration.active.lock();
        registration.signal.abort(&format!(
            "webhook rule \\"{}\\" was disposed",
            registration.id
        ));
    }

    /// Forget retired registrations whose invocations have all settled.
    fn prune(&self) {
        let mut state = self.state.lock().expect("runtime lock");
        state.retired.retain(|r| r.active.running() > 0);
    }

'''+s[b:]
s=s.replace("""        let rules = {
            let mut state = self.state.lock().expect("runtime lock");
            state.closing = true;
            std::mem::take(&mut state.rules)
        };
        // Abort every rule before waiting for any, so a slow rule cannot keep the others running.
        for registration in &rules {
            Self::abort(registration);
        }
        for registration in &rules {
            Self::join(registration);
        }
    }""","""        let rules = {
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
        self.prune();
    }""")
s=s.replace("""        let rules = self.state.lock().expect("runtime lock").rules.clone();
        for registration in rules {
            let handles: Vec<JoinHandle<()>> =
                std::mem::take(&mut *registration.active.lock().expect("active lock"));
            for handle in handles {
                let _ = handle.join();
            }
        }""","""        let rules = {
            let state = self.state.lock().expect("runtime lock");
            let mut rules = state.rules.clone();
            rules.extend(state.retired.iter().cloned());
            rules
        };
        for registration in rules {
            registration.active.wait();
        }""")
open(p,'w').write(s)
