//! The desktop's host runtime thread (integrator/briefs/thread-policy.md).
//!
//! The original desktop-host runs on one Node event loop: agents, sessions,
//! Host streams and the plugin host are touched by that loop only, in arrival
//! order. The desktop keeps that guarantee with one dedicated OS thread,
//! `dsh-host`, started once with the backend and kept for the app's life. It
//! drives a tokio current_thread runtime and a `LocalSet`, mounts the Host,
//! runs every request that reaches Host state, and runs Host teardown. Tauri
//! commands, IPC handlers, stream pulls and timer callbacks send a job and
//! await its reply; they never touch Host state on a Tauri thread.
//!
//! - [`HostThread::run`] runs a synchronous job inline in the loop, so jobs
//!   run one at a time in the order they were sent (the libuv-to-loop hand
//!   back).
//! - [`HostThread::spawn`] starts an async job as a local task on the loop
//!   (an IPC handler that awaits agent or session work). The task runs to its
//!   first await before the next job, and later jobs run while it waits, as a
//!   Node async handler does.
//! - [`HostThread::post`] queues a synchronous job without a reply.
//! - [`HostThread::shutdown`] closes the queue: jobs sent before still run,
//!   later ones fail with [`HostJobError::Unavailable`]; the thread then drops
//!   what is still pending and exits, and the returned future resolves once it
//!   has (the acknowledgement teardown waits for).
//!
//! The queue is the runtime's [`Mailbox`] (thread policy, layer B); the thread
//! calls [`ported_runtime::host_thread::enter`], and [`HostOnly`] puts the
//! policy's debug assertion (layer D) on every Host-state field of
//! [`crate::backend::Host`].
use std::{
    future::Future,
    ops::Deref,
    sync::{Arc, Mutex},
};
use ported_runtime::mailbox::{self, HostCx, Mailbox, MailboxError};
use tokio::sync::watch;

/// The runtime's thread policy (`ported_runtime::host_thread`) as the desktop
/// uses it.
pub(crate) mod policy {
    /// Mark the calling thread as the process's host thread.
    pub(crate) fn enter() {
        ported_runtime::host_thread::enter();
    }

    /// Whether the calling thread is the host thread.
    pub(crate) fn is_host_thread() -> bool {
        ported_runtime::host_thread::is_host_thread()
    }

    /// `debug_assert_host_thread!` with the Host field as its site: panics in
    /// debug builds and tests (mode `DSH_HOST_THREAD`) when Host state is
    /// reached off the host thread.
    #[track_caller]
    pub(crate) fn assert_host_thread(_site: &'static str) {
        #[cfg(debug_assertions)]
        ported_runtime::host_thread::assert_here(_site);
    }
}

/// A Host-state field: every access asserts (debug builds, tests) that it
/// happens on the host thread.
pub(crate) struct HostOnly<T> {
    value: T,
    site: &'static str,
}

impl<T> HostOnly<T> {
    pub(crate) fn new(site: &'static str, value: T) -> Self {
        Self { value, site }
    }
    /// Mutable access during mount, before the Host is published.
    pub(crate) fn get_mut(&mut self) -> &mut T {
        policy::assert_host_thread(self.site);
        &mut self.value
    }
}

impl<T> Deref for HostOnly<T> {
    type Target = T;
    #[track_caller]
    fn deref(&self) -> &T {
        policy::assert_host_thread(self.site);
        &self.value
    }
}

/// Why a host job did not answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HostJobError {
    /// Sent after shutdown, or dropped because the host thread exited first.
    Unavailable,
    /// The job panicked; the payload when it is text.
    Panicked(String),
}

impl std::fmt::Display for HostJobError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unavailable => f.write_str("Desktop Host is unavailable"),
            Self::Panicked(message) => write!(f, "Desktop Host task panicked: {message}"),
        }
    }
}

impl std::error::Error for HostJobError {}

impl From<MailboxError> for HostJobError {
    fn from(error: MailboxError) -> Self {
        match error {
            MailboxError::Refused { .. } => Self::Unavailable,
            MailboxError::Panicked { message, .. } => Self::Panicked(message),
        }
    }
}

pub(crate) fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|text| (*text).to_owned()))
        .unwrap_or_else(|| "Desktop Host worker panicked".to_owned())
}

/// The sending side of the host thread: `Send + Sync`, shared by the backend,
/// every admitted request and the Host's own timer callbacks.
pub(crate) struct HostThread {
    mailbox: Mailbox,
    exited: watch::Receiver<bool>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl HostThread {
    /// Start the host thread. It enters the thread policy before running jobs.
    pub(crate) fn start(name: &str) -> std::io::Result<Arc<Self>> {
        let (mailbox, lane) = mailbox::mailbox(name);
        let (exit, exited) = watch::channel(false);
        // thread-policy: allow(runtime, thread, block_on) the desktop's one host thread: it owns the Host and drives its current_thread runtime (thread-policy.md).
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let thread = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                policy::enter();
                let local = tokio::task::LocalSet::new();
                local.block_on(&runtime, lane.run(HostCx::new(None)));
                // Local tasks still pending (an idle stream pull) are dropped
                // here, on the host thread: their callers get
                // `HostJobError::Unavailable`.
                drop(local);
                drop(runtime);
                exit.send_replace(true);
            })?;
        Ok(Arc::new(Self {
            mailbox,
            exited,
            thread: Mutex::new(Some(thread)),
        }))
    }

    /// The thread's mailbox: the plugin-host root's `hostMailbox`
    /// (`ported_runtime::desktop_root`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn mailbox(&self) -> Mailbox {
        self.mailbox.clone()
    }

    /// Queue a synchronous job without waiting for it.
    pub(crate) fn post(&self, job: impl FnOnce() + Send + 'static) -> Result<(), HostJobError> {
        self.mailbox.post(move |_| job()).map_err(HostJobError::from)
    }

    /// Run `job` on the host thread, inline in the loop, and return its value.
    pub(crate) fn run<T, F>(&self, job: F) -> impl Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let reply = self.mailbox.request(move |_| job());
        async move { reply.await.map_err(HostJobError::from) }
    }

    /// Start `job`'s future as a local task on the host thread and return its
    /// output. The future need not be `Send`; it never leaves the host thread.
    pub(crate) fn spawn<T, F, Fut>(&self, job: F) -> impl Future<Output = Result<T, HostJobError>>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = T> + 'static,
        T: Send + 'static,
    {
        let reply = self.mailbox.request_async(move |_| job());
        async move { reply.await.map_err(HostJobError::from) }
    }

    /// Close the queue and wait until the host thread has run what was sent
    /// before and exited. Idempotent; never blocks the calling thread.
    pub(crate) fn shutdown(&self) -> impl Future<Output = ()> {
        self.mailbox.shutdown();
        let mut exited = self.exited.clone();
        let thread = self.thread.lock().unwrap().take();
        async move {
            let _ = exited.wait_for(|done| *done).await;
            // The thread has signalled its last step; reap it.
            drop(thread);
        }
    }

    /// Whether the host thread has exited.
    pub(crate) fn has_exited(&self) -> bool {
        *self.exited.borrow()
    }
}

#[cfg(test)]
#[path = "host_thread_tests.rs"]
mod tests;
