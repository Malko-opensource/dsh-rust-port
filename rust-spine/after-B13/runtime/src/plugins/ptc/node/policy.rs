//! Node PTC process invalidation after a committed Session file-policy
//! change (`policy-processes.ts` `PolicyProcesses`), and the shared
//! cleanup latch the provider's owners await.
use crate::plugin_host::BoxFuture;
use crate::plugins::permissions::sandbox::{SandboxExecutionPolicy, SandboxMode};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// A once-settled value any number of tasks can await (a shared Promise).
#[derive(Clone)]
pub struct Latch<T: Clone> {
    sender: Arc<watch::Sender<Option<T>>>,
}

impl<T: Clone + Send + Sync + 'static> Latch<T> {
    pub fn new() -> Self {
        Self { sender: Arc::new(watch::channel(None).0) }
    }
    /// Settle once; later calls are ignored.
    pub fn set(&self, value: T) {
        self.sender.send_if_modified(|slot| {
            if slot.is_some() {
                return false;
            }
            *slot = Some(value);
            true
        });
    }
    pub fn get(&self) -> Option<T> {
        self.sender.borrow().clone()
    }
    pub async fn wait(&self) -> T {
        let mut receiver = self.sender.subscribe();
        let value = receiver.wait_for(Option::is_some).await.expect("latch sender alive").clone();
        value.expect("settled")
    }
}

impl<T: Clone + Send + Sync + 'static> Default for Latch<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// An idempotent cancellation with awaited cleanup.
pub type Release = Arc<dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync>;

struct Entry {
    key: u64,
    session_id: String,
    mode: SandboxMode,
    release: Release,
    invalidated: bool,
    cleanup: Option<Latch<Result<(), String>>>,
}

/// Owns asynchronous process cleanup without delaying permission setters.
#[derive(Default)]
pub struct PolicyProcesses {
    entries: Mutex<(u64, Vec<Entry>)>,
}

impl PolicyProcesses {
    /// `register(policy, release)`: track until removal; agentless policies are not tracked.
    /// `current_mode` is the Session's resolved mode, when the Session is live.
    pub fn register(
        self: &Arc<Self>,
        policy: &SandboxExecutionPolicy,
        current_mode: Option<SandboxMode>,
        release: Release,
    ) -> Option<u64> {
        let session_id = policy.session_id.clone()?;
        let mut entries = self.entries.lock().unwrap();
        entries.0 += 1;
        let key = entries.0;
        entries.1.push(Entry {
            key,
            session_id,
            mode: current_mode.unwrap_or(policy.mode),
            release,
            invalidated: false,
            cleanup: None,
        });
        Some(key)
    }

    pub fn unregister(&self, key: Option<u64>) {
        if let Some(key) = key {
            self.entries.lock().unwrap().1.retain(|entry| entry.key != key);
        }
    }

    /// The `session/event` listener for `sandbox/mode`: invalidate and begin
    /// cleanup of every process of `session_id` launched under another mode.
    pub fn on_mode(self: &Arc<Self>, session_id: &str, mode: SandboxMode, warn: Arc<dyn Fn(String) + Send + Sync>) {
        let keys: Vec<u64> = {
            let mut entries = self.entries.lock().unwrap();
            entries
                .1
                .iter_mut()
                .filter(|entry| entry.session_id == session_id && entry.mode != mode)
                .map(|entry| {
                    entry.invalidated = true;
                    entry.key
                })
                .collect()
        };
        for key in keys {
            let this = self.clone();
            let warn = warn.clone();
            tokio::spawn(async move {
                if let Err(error) = this.release(key).await {
                    warn(error);
                }
            });
        }
    }

    fn release(self: &Arc<Self>, key: u64) -> BoxFuture<'static, Result<(), String>> {
        let (latch, release, fresh) = {
            let mut entries = self.entries.lock().unwrap();
            let Some(entry) = entries.1.iter_mut().find(|entry| entry.key == key) else {
                return Box::pin(async { Ok(()) });
            };
            match &entry.cleanup {
                Some(latch) => (latch.clone(), entry.release.clone(), false),
                None => {
                    let latch = Latch::new();
                    entry.cleanup = Some(latch.clone());
                    (latch, entry.release.clone(), true)
                }
            }
        };
        if fresh {
            let this = self.clone();
            let settle = latch.clone();
            tokio::spawn(async move {
                let result = release().await;
                {
                    let mut entries = this.entries.lock().unwrap();
                    match &result {
                        Ok(()) => entries.1.retain(|entry| entry.key != key),
                        Err(_) => {
                            if let Some(entry) = entries.1.iter_mut().find(|entry| entry.key == key) {
                                entry.cleanup = None;
                            }
                        }
                    }
                }
                settle.set(result);
            });
        }
        Box::pin(async move { latch.wait().await })
    }

    async fn settle(self: &Arc<Self>, keys: Vec<u64>) -> Result<(), String> {
        let waits: Vec<_> = keys.into_iter().map(|key| self.release(key)).collect();
        let mut first = Ok(());
        for wait in waits {
            if let Err(error) = wait.await {
                if first.is_ok() {
                    first = Err(error);
                }
            }
        }
        first
    }

    /// `wait(sessionId)`: await cleanup of the session's invalidated processes.
    pub async fn wait(self: &Arc<Self>, session_id: Option<&str>) -> Result<(), String> {
        let keys: Vec<u64> = self
            .entries
            .lock()
            .unwrap()
            .1
            .iter()
            .filter(|entry| Some(entry.session_id.as_str()) == session_id && entry.invalidated)
            .map(|entry| entry.key)
            .collect();
        self.settle(keys).await
    }

    /// Provider disposal: settle every tracked process.
    pub async fn settle_all(self: &Arc<Self>) -> Result<(), String> {
        let keys: Vec<u64> = self.entries.lock().unwrap().1.iter().map(|entry| entry.key).collect();
        self.settle(keys).await
    }
}
