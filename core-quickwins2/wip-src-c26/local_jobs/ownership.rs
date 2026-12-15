//! Admission and cleanup for one exact live agent instance.
use super::*;
use crate::update_admission::RequestLease;
use std::{num::NonZeroU64, sync::Weak};

pub trait JobOwners: Send + Sync {
    fn get(&self, session: &WireText) -> Option<Arc<LiveJobOwner>>;
}

pub struct LiveJobOwner {
    id: WireText,
    scope: Option<Scope>,
    journal: Option<Arc<dyn SessionJobJournal>>,
    admission: Admission,
    registries: Mutex<Vec<Weak<LocalJobs>>>,
    shutdown: tokio::sync::Mutex<()>,
}

impl LiveJobOwner {
    pub fn new(
        id: WireText,
        scope: Option<Scope>,
        journal: Option<Arc<dyn SessionJobJournal>>,
    ) -> Self {
        Self {
            id,
            scope,
            journal,
            admission: Admission::default(),
            registries: Mutex::default(),
            shutdown: tokio::sync::Mutex::default(),
        }
    }

    pub fn id(&self) -> &WireText {
        &self.id
    }

    pub(super) fn admit(&self, registry: &Arc<LocalJobs>) -> Option<RequestLease> {
        let lease = self.admission.enter()?;
        let weak = Arc::downgrade(registry);
        let mut registries = self.registries.lock().unwrap();
        if !registries.iter().any(|registered| registered.ptr_eq(&weak)) {
            registries.push(weak);
        }
        Some(lease)
    }

    pub(super) fn detach(&self, registry: &LocalJobs) {
        let ptr = std::ptr::from_ref(registry);
        self.registries
            .lock()
            .unwrap()
            .retain(|registered| registered.as_ptr() != ptr);
    }

    /// Called by the live agent's teardown effect before its Session detaches.
    pub async fn dispose(self: &Arc<Self>) {
        let _shutdown = self.shutdown.lock().await;
        self.admission.stop();
        self.admission.drain().await;
        let registries = self.registries.lock().unwrap().clone();
        for registry in registries
            .into_iter()
            .filter_map(|registry| registry.upgrade())
        {
            registry.dispose_owned(self).await;
        }
        self.registries.lock().unwrap().clear();
    }

    pub(super) fn bindings(&self, tool_call: Option<ToolCall>) -> JobBindings {
        JobBindings {
            scope: self.scope.clone(),
            journal: self.journal.clone(),
            tool_call,
        }
    }
}

#[derive(Clone, Copy)]
pub struct JobConfig {
    pub max_concurrent_jobs_per_owner: NonZeroU64,
    pub retain_bytes: NonZeroU64,
    pub settled_retain_bytes: NonZeroU64,
    pub pump_poll_ms: NonZeroU64,
}

impl Default for JobConfig {
    fn default() -> Self {
        Self {
            max_concurrent_jobs_per_owner: NonZeroU64::new(DEFAULT_MAX_ACTIVE).unwrap(),
            retain_bytes: NonZeroU64::new(RETAIN_BYTES).unwrap(),
            settled_retain_bytes: NonZeroU64::new(SETTLED_RETAIN_BYTES).unwrap(),
            pump_poll_ms: NonZeroU64::new(DEFAULT_POLL_MS).unwrap(),
        }
    }
}

impl JobConfig {
    pub fn from_profile(value: &serde_json::Value) -> Result<Self, String> {
        let defaults = Self::default();
        if value.is_null() {
            return Ok(defaults);
        }
        let config = value.as_object().ok_or("Local Jobs config must be an object")?;
        let number = |key: &str, default| match config.get(key) {
            None => Ok(default),
            Some(value) => value.as_f64()
                .and_then(crate::session_files::format_count)
                .and_then(NonZeroU64::new)
                .ok_or_else(|| format!("Local Jobs config {key} must be a positive safe integer")),
        };
        Ok(Self {
            max_concurrent_jobs_per_owner: number("maxConcurrentJobsPerOwner", defaults.max_concurrent_jobs_per_owner)?,
            retain_bytes: number("retainBytes", defaults.retain_bytes)?,
            settled_retain_bytes: number("settledRetainBytes", defaults.settled_retain_bytes)?,
            pump_poll_ms: number("pumpPollMs", defaults.pump_poll_ms)?,
        })
    }
}

pub struct JobRequest {
    pub kind: WireText,
    pub label: WireText,
    pub owner: Option<WireText>,
    pub tool_call: Option<ToolCall>,
    pub output_limit_bytes: Option<u64>,
}

#[derive(Default)]
pub(super) struct Controllers {
    state: Mutex<ControllerState>,
}

#[derive(Default)]
struct ControllerState {
    next: u64,
    scopes: IndexMap<u64, Option<Scope>>,
}

pub struct Controller {
    controllers: Weak<Controllers>,
    id: u64,
}

impl Drop for Controller {
    fn drop(&mut self) {
        if let Some(controllers) = self.controllers.upgrade() {
            controllers
                .state
                .lock()
                .unwrap()
                .scopes
                .shift_remove(&self.id);
        }
    }
}

pub(super) fn same_owner(
    left: Option<&Arc<LiveJobOwner>>,
    right: Option<&Arc<LiveJobOwner>>,
) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => Arc::ptr_eq(left, right),
        _ => false,
    }
}

impl LocalJobs {
    pub fn new(owners: Option<Arc<dyn JobOwners>>, config: JobConfig) -> Self {
        Self {
            owners,
            config,
            ..Self::default()
        }
    }

    pub fn attach_controller(&self, scope: Option<Scope>) -> Controller {
        let mut state = self.controllers.state.lock().unwrap();
        let id = state.next;
        state.next = id.checked_add(1).expect("controller id overflow");
        state.scopes.insert(id, scope);
        Controller {
            controllers: Arc::downgrade(&self.controllers),
            id,
        }
    }

    pub(super) fn can_serve(&self, owner: Option<&LiveJobOwner>) -> bool {
        let state = self.controllers.state.lock().unwrap();
        if state.scopes.values().any(Option::is_none) {
            return true;
        }
        let Some(scope) = owner.and_then(|owner| owner.scope.as_ref()) else {
            return false;
        };
        let chain = scope.chain();
        state
            .scopes
            .values()
            .flatten()
            .any(|controller| chain.iter().any(|layer| layer.same(controller)))
    }

    pub(super) fn remember_owner(&self, owner: &Arc<LiveJobOwner>) {
        let owner = Arc::downgrade(owner);
        let mut attached = self.attached_owners.lock().unwrap();
        attached.retain(|entry| entry.strong_count() > 0);
        if !attached.iter().any(|entry| entry.ptr_eq(&owner)) {
            attached.push(owner);
        }
    }

    pub(super) fn resolve_owner(
        &self,
        requested: Option<&WireText>,
    ) -> Result<Option<Arc<LiveJobOwner>>, AccessError> {
        let Some(session) = requested else {
            return Ok(None);
        };
        let registry = self.owners.as_ref().ok_or_else(|| AccessError {
            code: "JOB_OWNER_REGISTRY_UNAVAILABLE",
            message: OWNER_REGISTRY_MISSING.into(),
        })?;
        registry
            .get(session)
            .filter(|owner| owner.id() == session)
            .map(Some)
            .ok_or_else(|| owner_not_live(session))
    }
}

pub(super) fn owner_not_live(session: &WireText) -> AccessError {
    AccessError {
        code: "JOB_OWNER_NOT_LIVE",
        message: format!(
            "{OWNER_NOT_LIVE_PREFIX}{}{OWNER_NOT_LIVE_SUFFIX}",
            String::from_utf16_lossy(&session.0)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::sync::oneshot;

    fn text(value: &str) -> WireText {
        WireText(value.encode_utf16().collect())
    }

    struct Owners(Mutex<Option<Arc<LiveJobOwner>>>);
    impl JobOwners for Owners {
        fn get(&self, session: &WireText) -> Option<Arc<LiveJobOwner>> {
            self.0
                .lock()
                .unwrap()
                .as_ref()
                .filter(|owner| owner.id() == session)
                .cloned()
        }
    }

    fn request(owner: Option<WireText>) -> JobRequest {
        JobRequest {
            kind: text("demo"),
            label: text("test"),
            owner,
            tool_call: None,
            output_limit_bytes: None,
        }
    }

    fn pending_hooks(
        _: Producer,
    ) -> Result<Hooks<impl Future<Output = Result<Outcome, WireText>>>, WireText> {
        let (done, outcome) = oneshot::channel();
        let done = Mutex::new(Some(done));
        Ok(Hooks {
            cancel: Arc::new(move |reason| {
                if let Some(done) = done.lock().unwrap().take() {
                    let _ = done.send(Outcome {
                        status: TerminalStatus::Killed,
                        detail: reason,
                        exit_code: None,
                        result: None,
                    });
                }
                Ok(())
            }),
            done: async move { outcome.await.map_err(|_| text("missing outcome")) },
        })
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "job ownership parity is verified on Windows")]
    async fn replacement_agent_has_its_own_quota_and_is_not_disposed_with_predecessor() {
        let session = text("session");
        let ancestor = Scope::new(None);
        let owner = Arc::new(LiveJobOwner::new(
            session.clone(),
            Some(Scope::new(Some(ancestor.clone()))),
            None,
        ));
        let owners = Arc::new(Owners(Mutex::new(Some(owner.clone()))));
        let config = JobConfig {
            max_concurrent_jobs_per_owner: NonZeroU64::new(1).unwrap(),
            ..JobConfig::default()
        };
        let jobs = Arc::new(LocalJobs::new(Some(owners.clone()), config));
        let other = jobs.attach_controller(Some(Scope::new(None)));
        assert!(matches!(
            jobs.start(request(Some(session.clone())), vec![], pending_hooks),
            Err(AccessError {
                code: "JOB_CONTROLLER_UNAVAILABLE",
                ..
            })
        ));
        drop(other);

        let scoped = jobs.attach_controller(Some(ancestor.clone()));
        let old = jobs
            .start(request(Some(session.clone())), vec![], pending_hooks)
            .unwrap();
        let issued = String::from_utf16_lossy(&old.0);
        assert_eq!(issued.len(), 21);
        assert!(
            issued.starts_with("demo-") && issued[5..].bytes().all(|byte| byte.is_ascii_hexdigit())
        );
        assert!(matches!(
            jobs.start(request(Some(session.clone())), vec![], pending_hooks),
            Err(AccessError {
                code: "JOB_LIMIT_REACHED",
                ..
            })
        ));
        assert!(matches!(
            jobs.start(request(None), vec![], pending_hooks),
            Err(AccessError {
                code: "JOB_CONTROLLER_UNAVAILABLE",
                ..
            })
        ));

        let replacement = Arc::new(LiveJobOwner::new(session.clone(), Some(ancestor), None));
        *owners.0.lock().unwrap() = Some(replacement.clone());
        let new = jobs
            .start(request(Some(session.clone())), vec![], pending_hooks)
            .unwrap();
        assert_ne!(old, new);
        tokio::time::timeout(Duration::from_secs(3), owner.dispose())
            .await
            .unwrap();
        assert!(jobs.get(&old, Some(&session)).is_err());
        assert_eq!(
            jobs.get(&new, Some(&session)).unwrap().status,
            Status::Running
        );

        drop(scoped);
        let global = jobs.attach_controller(None);
        let second_global = jobs.attach_controller(None);
        drop(global);
        let unowned = jobs.start(request(None), vec![], pending_hooks).unwrap();
        assert_eq!(jobs.get(&unowned, None).unwrap().status, Status::Running);
        drop(second_global);
        tokio::time::timeout(Duration::from_secs(3), jobs.dispose())
            .await
            .unwrap();
        assert!(jobs.list(Some(&session)).is_empty());
    }
    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "job ownership parity is verified on Windows")]
    async fn interrupted_owner_cleanup_can_resume_without_recancelling() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let session = text("owner");
        let owner = Arc::new(LiveJobOwner::new(session.clone(), None, None));
        let owners = Arc::new(Owners(Mutex::new(Some(owner.clone()))));
        let jobs = Arc::new(LocalJobs::new(Some(owners), JobConfig::default()));
        let _controller = jobs.attach_controller(None);
        let (finished, outcome) = oneshot::channel();
        let cancels = Arc::new(AtomicUsize::new(0));
        let count = cancels.clone();
        let job = jobs
            .start(request(Some(session.clone())), vec![], |_| {
                Ok(Hooks {
                    cancel: Arc::new(move |_| {
                        count.fetch_add(1, Ordering::Relaxed);
                        Ok(())
                    }),
                    done: async { outcome.await.map_err(|_| text("missing outcome")) },
                })
            })
            .unwrap();

        assert!(
            tokio::time::timeout(Duration::from_millis(10), owner.dispose())
                .await
                .is_err()
        );
        assert_eq!(cancels.load(Ordering::Relaxed), 1);
        assert_eq!(
            jobs.get(&job, Some(&session)).unwrap().status,
            Status::Stopping
        );
        let _ = finished.send(Outcome {
            status: TerminalStatus::Killed,
            detail: None,
            exit_code: None,
            result: None,
        });
        tokio::time::timeout(Duration::from_secs(3), owner.dispose())
            .await
            .unwrap();
        assert!(jobs.get(&job, Some(&session)).is_err());
        assert_eq!(cancels.load(Ordering::Relaxed), 1);
    }
}
