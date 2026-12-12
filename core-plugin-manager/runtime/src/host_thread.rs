//! The runtime (host) thread and the checks that keep host state on it.
//!
//! Thread policy (integrator/briefs/thread-policy.md), layer D. The original
//! runs on one Node event loop: agents, sessions and plugin-host state are
//! touched by one thread. The port keeps that guarantee: host state lives on
//! the thread that drives the main current_thread runtime, other threads do
//! I/O or compute and hand results back through a [`crate::mailbox::Mailbox`].
//!
//! - [`enter`] marks the calling thread as a host thread. `sdk_cli::run`
//!   calls it next to the main runtime; the desktop calls it once on its host
//!   thread.
//! - [`debug_assert_host_thread!`](crate::debug_assert_host_thread) at a host
//!   entry point panics in debug builds and tests when the entry point is
//!   reached from a thread that is not a host thread. It compiles to nothing
//!   in release builds.
//! - [`Holder`] and [`ReentrantGate`] replace `ThreadId`-based reentrancy
//!   checks (see "Reentrancy" below).
//!
//! # Which threads count as foreign
//! A thread is a host thread when it called [`enter`]. A thread is foreign
//! when it was started through [`crate::offthread`] (both doors mark it), when
//! it is a tokio blocking-pool or worker thread (tokio names them
//! `tokio-runtime-worker`), or when it has no name (a bare
//! `std::thread::spawn`). Any other thread is unclaimed:
//! - after [`enter`] ran in a non-test build (the dsh process, the desktop),
//!   an unclaimed thread is foreign too: one host thread per process;
//! - in the crate's own test build an unclaimed named thread is allowed, so
//!   each test thread may act as its own host while threads it starts are
//!   still caught. A named raw `std::thread::Builder` thread is not caught in
//!   tests; the ratchet (tools/thread-policy.mjs) counts those sites until
//!   they move to [`crate::offthread::thread`], which marks them.
//!
//! # Modes
//! `DSH_HOST_THREAD` selects what a violation does (read once per process):
//! `panic` (default), `log` (record and continue) or `off`. When
//! `DSH_HOST_THREAD_LOG` names a file, every violation appends one line to it
//! (site, thread, reason, the crate's frames of the backtrace), whatever the
//! mode. A violation found while the thread already unwinds is logged, never
//! raised (a second panic would abort).
//!
//! # Reentrancy
//! Several modules decide "is this a re-entry?" by comparing
//! `std::thread::current().id()` with a stored owner. On the single
//! current_thread runtime every task shares one ThreadId, so a different task
//! that interleaves at an `.await` looks like a re-entry of the owner (and runs
//! inline), and a blocking `Condvar` wait for another owner parks the only
//! runtime thread (a deadlock when the owner is a task on it). [`Holder`]
//! names the logical owner instead: the current tokio task when there is one,
//! else the OS thread. Synchronous nesting inside one task keeps one holder
//! (a true re-entry); another task has another holder. [`ReentrantGate`] is
//! the reentrant lock built on it: [`ReentrantGate::try_enter`] for
//! synchronous callers (never blocks; `Busy` when another holder owns it) and
//! [`ReentrantGate::enter`] for async callers (waits without parking the
//! thread). How each existing site switches is in the notes at the end of
//! this file.
#![allow(clippy::disallowed_methods)]

use std::cell::Cell;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::ThreadId;

/// Whether the current thread may touch host state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Called [`enter`].
    Host,
    /// Started through [`crate::offthread`] (or marked by [`mark_foreign`]).
    Foreign,
    /// Neither.
    Unclaimed,
}

thread_local! {
    static ROLE: Cell<Role> = const { Cell::new(Role::Unclaimed) };
    /// Inside an `offthread::blocking` job: no way back to host state at all.
    static BLOCKING_JOB: Cell<bool> = const { Cell::new(false) };
}

/// The first thread that called [`enter`] (the process's host thread).
static FIRST_HOST: OnceLock<ThreadId> = OnceLock::new();
/// Set by [`enter`] outside the crate's test build: unclaimed threads are foreign.
static STRICT: AtomicBool = AtomicBool::new(false);

/// Mark the current thread as the runtime (host) thread. Call it once on the
/// thread that drives the main current_thread runtime, before host state is
/// built: `sdk_cli::run` does, the desktop calls it on its host thread.
/// Outside the crate's own tests it also makes every unclaimed thread of the
/// process foreign. Calling it again on the same thread is harmless. A call
/// on a second thread makes that thread a host thread too (tests run one
/// host per test thread); a process should have one, and
/// [`host_thread_id`] reports only the first.
pub fn enter() {
    ROLE.with(|role| role.set(Role::Host));
    let _ = FIRST_HOST.set(std::thread::current().id());
    if !cfg!(test) {
        STRICT.store(true, Ordering::Relaxed);
    }
}

/// Mark the current thread foreign for its whole life. The doors in
/// [`crate::offthread`] call it; a runtime built for a foreign thread may call
/// it from `on_thread_start`.
pub fn mark_foreign() {
    ROLE.with(|role| role.set(Role::Foreign));
}

/// Mark the current thread foreign until the guard drops (pool threads are
/// reused, so a blocking job restores the thread's previous role).
pub(crate) fn foreign_scope() -> RoleScope {
    let previous = ROLE.with(|role| role.replace(Role::Foreign));
    RoleScope {
        previous,
        blocking: None,
    }
}

/// [`foreign_scope`] for an `offthread::blocking` job: also refuses
/// `Reply::wait` (the job's awaiting task may be what the mailbox waits on).
pub(crate) fn blocking_job_scope() -> RoleScope {
    let mut scope = foreign_scope();
    scope.blocking = Some(BLOCKING_JOB.with(|flag| flag.replace(true)));
    scope
}

/// Whether the current thread runs an `offthread::blocking` job.
pub fn in_blocking_job() -> bool {
    BLOCKING_JOB.with(Cell::get)
}

/// Restores the thread's previous role on drop.
pub(crate) struct RoleScope {
    previous: Role,
    blocking: Option<bool>,
}

impl Drop for RoleScope {
    fn drop(&mut self) {
        ROLE.with(|role| role.set(self.previous));
        if let Some(previous) = self.blocking {
            BLOCKING_JOB.with(|flag| flag.set(previous));
        }
    }
}

/// The current thread's recorded role.
pub fn role() -> Role {
    ROLE.with(Cell::get)
}

/// Whether the current thread is a host thread (it called [`enter`]).
pub fn is_host_thread() -> bool {
    role() == Role::Host
}

/// The process's host thread, once [`enter`] ran.
pub fn host_thread_id() -> Option<ThreadId> {
    FIRST_HOST.get().copied()
}

/// Why the current thread may not touch host state, or `None` when it may.
pub fn violation() -> Option<String> {
    classify(
        role(),
        std::thread::current().name(),
        STRICT.load(Ordering::Relaxed),
    )
}

/// The rule behind [`violation`]: `strict` is set once [`enter`] ran in a
/// non-test build (one host thread per process; every other thread foreign).
fn classify(role: Role, name: Option<&str>, strict: bool) -> Option<String> {
    match role {
        Role::Host => None,
        Role::Foreign => Some("thread started through offthread (foreign)".into()),
        Role::Unclaimed => match name {
            None => Some("unnamed thread (bare std::thread::spawn, or a main thread that never entered)".into()),
            Some("tokio-rt-worker" | "tokio-runtime-worker") => {
                Some("tokio blocking-pool or worker thread (spawn_blocking, a multi-thread runtime)".into())
            }
            Some(_) if strict => Some("not the runtime thread entered by host_thread::enter".into()),
            Some(_) => None,
        },
    }
}

/// What a violation does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Panic,
    Log,
    Off,
}

/// The process's mode (`DSH_HOST_THREAD`, read once).
pub fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("DSH_HOST_THREAD").as_deref() {
        Ok("log") => Mode::Log,
        Ok("off") => Mode::Off,
        _ => Mode::Panic,
    })
}

/// The body of [`debug_assert_host_thread!`](crate::debug_assert_host_thread).
#[doc(hidden)]
#[track_caller]
pub fn assert_here(site: &'static str) {
    if let Some(reason) = violation() {
        report(site, &reason, mode());
    }
}

/// Record a violation at `site` and act on it in `mode`.
#[track_caller]
pub(crate) fn report(site: &'static str, reason: &str, mode: Mode) {
    if mode == Mode::Off {
        return;
    }
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("<unnamed>");
    log_violation(site, name, reason);
    if mode == Mode::Panic && !std::thread::panicking() {
        panic!("host state reached off the runtime thread at {site} on thread {name:?}: {reason}");
    }
}

/// Append one line to `DSH_HOST_THREAD_LOG` when it is set.
fn log_violation(site: &str, thread: &str, reason: &str) {
    static LOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let log = LOG.get_or_init(|| {
        let path = std::env::var_os("DSH_HOST_THREAD_LOG")?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
    let Some(log) = log else { return };
    let backtrace = std::backtrace::Backtrace::force_capture().to_string();
    let frames: Vec<&str> = backtrace
        .lines()
        .map(str::trim)
        .filter(|line| {
            line.contains("ported_runtime::")
                && !line.contains("host_thread::")
                && !line.contains("{{closure}}")
        })
        .map(|line| line.split_once(": ").map_or(line, |(_, frame)| frame))
        .take(8)
        .collect();
    let mut file = log.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let _ = writeln!(file, "{site}\t{thread}\t{reason}\t{}", frames.join(" < "));
}

/// Panic (debug builds and tests) when host state is reached from a thread
/// that is not a host thread; nothing in release builds. Put it first in a
/// host entry point (Agent/AgentHandle methods, Context and registry
/// mutations, event dispatch, persistence writers).
#[macro_export]
macro_rules! debug_assert_host_thread {
    () => {{
        #[cfg(debug_assertions)]
        {
            $crate::host_thread::assert_here(concat!(module_path!(), " ", file!(), ":", line!()));
        }
    }};
}

/// The logical owner of a reentrant region: the current tokio task when the
/// caller runs inside one, else the OS thread (synchronous code outside any
/// task, including the root future of `block_on`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Holder {
    Task(tokio::task::Id),
    Thread(ThreadId),
}

impl Holder {
    /// The current holder.
    pub fn current() -> Holder {
        match tokio::task::try_id() {
            Some(id) => Holder::Task(id),
            None => Holder::Thread(std::thread::current().id()),
        }
    }

    /// Whether this holder is a tokio task (it must not block its thread
    /// waiting for another holder on the same runtime).
    pub fn is_task(self) -> bool {
        matches!(self, Holder::Task(_))
    }
}

/// A reentrant gate owned by one [`Holder`] at a time; the owner may enter
/// again (depth counted). Replaces `(ThreadId, depth)` + `Condvar` gates.
#[derive(Default)]
pub struct ReentrantGate {
    owner: Mutex<Option<(Holder, usize)>>,
    released: tokio::sync::Notify,
}

/// Another holder owns the gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Busy {
    pub owner: Holder,
}

/// Leaves the gate (one level) on drop.
#[must_use = "the gate is left when the guard drops"]
pub struct GateGuard<'a> {
    gate: &'a ReentrantGate,
}

impl ReentrantGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enter without waiting: free, or already owned by the current holder
    /// (one level deeper). `Busy` when another holder owns it; a synchronous
    /// caller then queues its work or fails loudly, it never blocks.
    pub fn try_enter(&self) -> Result<GateGuard<'_>, Busy> {
        let me = Holder::current();
        let mut owner = self.owner.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match owner.as_mut() {
            None => *owner = Some((me, 1)),
            Some((holder, depth)) if *holder == me => *depth += 1,
            Some((holder, _)) => return Err(Busy { owner: *holder }),
        }
        Ok(GateGuard { gate: self })
    }

    /// Enter, waiting asynchronously (the runtime thread keeps running other
    /// tasks, the owner among them) while another holder owns the gate.
    pub async fn enter(&self) -> GateGuard<'_> {
        loop {
            let released = self.released.notified();
            tokio::pin!(released);
            released.as_mut().enable();
            if let Ok(guard) = self.try_enter() {
                return guard;
            }
            released.await;
        }
    }

    /// Whether the current holder owns the gate (a re-entry when true).
    pub fn held_by_current(&self) -> bool {
        self.holder() == Some(Holder::current())
    }

    /// The owning holder, if any.
    pub fn holder(&self) -> Option<Holder> {
        self.owner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .map(|(holder, _)| holder)
    }
}

impl Drop for GateGuard<'_> {
    fn drop(&mut self) {
        let mut owner = self
            .gate
            .owner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, depth)) = owner.as_mut() {
            *depth -= 1;
            if *depth == 0 {
                *owner = None;
                drop(owner);
                self.gate.released.notify_waiters();
            }
        }
    }
}

// How the ThreadId reentrancy sites switch (do not edit them here; each area
// owner applies its own):
//
// - plugins/agent_loop.rs `publishing: Option<ThreadId>` (deliver sets it,
//   `publishing_on_current_thread` compares; callers shell/tool_jobs.rs and
//   agentflow/interim_host.rs): store `Option<Holder>` and compare with
//   `Holder::current()`. Listeners are synchronous, so a re-entering append
//   comes from the same task: same holder, refused as today; an append from
//   another task now commits instead of being refused. Rename to
//   `publishing_in_current_holder` (or keep the name with a doc change).
// - plugins/agentflow/dispatcher.rs `Slot.owner: Option<(ThreadId, usize)>`,
//   `Table.waiting: HashMap<ThreadId, String>`: key both by `Holder`; the
//   cycle guard (`waits_on`) stays, over holders. The `Condvar` wait in
//   `enter` must not run when the caller is a task on the runtime thread:
//   make `enter` async (`Notify` as in `ReentrantGate::enter`), or, for the
//   synchronous event path (`offer`), keep queuing into the owner's inbox
//   when `try_enter` reports `Busy`.
// - plugins/permissions/permission_presets.rs `SwitchGate`: replace with
//   `ReentrantGate`; `presets.set` awaits `gate.enter()`, the synchronous
//   paths use `try_enter` and report the switch as busy.
// - plugins/fs/watch.rs (lines 48-89) and plugins/skill/watch.rs (511): the
//   gates that skip a callback re-entering from the watcher's own thread
//   become `Holder` comparisons once the callbacks run as mailbox jobs on
//   the runtime thread (the watcher thread then never calls into them).
// - experimental/cua/native_wire.rs (503, 747, 1180): module-private (class
//   C); switch to `Holder` only where the region spans an `.await`.
// - Tests that spawn a thread to stand for "another caller" (agent_loop.rs
//   inject-while-delivering, shell/tool_jobs.rs publish_concurrently,
//   agentflow/tests.rs, permissions/tests.rs) spawn a second task on the
//   same current_thread runtime instead.

#[cfg(test)]
mod tests {
    use super::*;

    fn current_thread_runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn enter_marks_the_thread_and_a_test_thread_is_allowed() {
        let handle = std::thread::Builder::new()
            .name("host_thread::tests::probe".into())
            .spawn(|| {
                let before = (role(), violation().is_none());
                enter();
                (before, role(), violation().is_none())
            })
            .unwrap();
        let (before, after, allowed) = handle.join().unwrap();
        assert_eq!(before, (Role::Unclaimed, true));
        assert_eq!(after, Role::Host);
        assert!(allowed);
    }

    #[test]
    fn bare_and_pool_threads_are_foreign() {
        let bare = std::thread::spawn(violation).join().unwrap();
        assert!(bare.unwrap().contains("unnamed"));
        let runtime = current_thread_runtime();
        let pool = runtime
            .block_on(async { tokio::task::spawn_blocking(violation).await })
            .unwrap();
        assert!(pool.unwrap().contains("spawn_blocking"));
    }

    #[test]
    fn the_strict_rule_makes_every_other_thread_foreign() {
        assert_eq!(classify(Role::Host, None, true), None);
        assert!(classify(Role::Unclaimed, Some("tauri-ui"), true).is_some());
        assert_eq!(classify(Role::Unclaimed, Some("tauri-ui"), false), None);
        assert!(classify(Role::Unclaimed, Some("tokio-rt-worker"), false).is_some());
        assert!(classify(Role::Unclaimed, None, false).is_some());
        assert!(classify(Role::Foreign, Some("x::y"), false).is_some());
    }

    #[test]
    fn a_blocking_job_scope_is_foreign_and_restores_both_flags() {
        std::thread::Builder::new()
            .name("host_thread::tests::blocking".into())
            .spawn(|| {
                {
                    let _job = blocking_job_scope();
                    assert!(in_blocking_job());
                    assert_eq!(role(), Role::Foreign);
                }
                assert!(!in_blocking_job());
                assert_eq!(role(), Role::Unclaimed);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn a_foreign_scope_restores_the_previous_role() {
        std::thread::Builder::new()
            .name("host_thread::tests::scope".into())
            .spawn(|| {
                enter();
                {
                    let _scope = foreign_scope();
                    assert!(violation().is_some());
                }
                assert!(violation().is_none());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn the_macro_panics_off_the_host_thread_in_panic_mode() {
        let result = std::thread::spawn(|| {
            if let Some(reason) = violation() {
                report("tests site", &reason, Mode::Panic);
            }
        })
        .join();
        let message = result.unwrap_err();
        let message = message.downcast_ref::<String>().unwrap();
        assert!(message.contains("tests site"), "{message}");
        // Log mode records and continues.
        std::thread::spawn(|| {
            if let Some(reason) = violation() {
                report("tests site", &reason, Mode::Log);
            }
        })
        .join()
        .unwrap();
    }

    #[test]
    fn the_macro_passes_on_a_host_thread() {
        std::thread::Builder::new()
            .name("host_thread::tests::macro".into())
            .spawn(|| {
                enter();
                crate::debug_assert_host_thread!();
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn a_task_is_its_own_holder_and_nesting_keeps_it() {
        let runtime = current_thread_runtime();
        runtime.block_on(async {
            let outer = Holder::current();
            assert!(!outer.is_task(), "block_on's root future is the thread");
            let local = tokio::task::LocalSet::new();
            local
                .run_until(async {
                    let a = tokio::task::spawn_local(async { Holder::current() });
                    let b = tokio::task::spawn_local(async { Holder::current() });
                    let (a, b) = (a.await.unwrap(), b.await.unwrap());
                    assert!(a.is_task() && b.is_task());
                    assert_ne!(a, b, "two tasks on one thread are two holders");
                })
                .await;
        });
    }

    #[test]
    fn the_gate_tells_interleaved_tasks_from_re_entry() {
        use std::rc::Rc;
        let runtime = current_thread_runtime();
        let local = tokio::task::LocalSet::new();
        local.block_on(&runtime, async {
            let gate = Rc::new(ReentrantGate::new());
            let (hold_tx, hold_rx) = tokio::sync::oneshot::channel::<()>();
            let (held_tx, held_rx) = tokio::sync::oneshot::channel::<()>();
            let owner = tokio::task::spawn_local({
                let gate = gate.clone();
                async move {
                    let _outer = gate.try_enter().unwrap();
                    // Synchronous re-entry within the same task.
                    let inner = gate.try_enter();
                    assert!(inner.is_ok());
                    assert!(gate.held_by_current());
                    drop(inner);
                    held_tx.send(()).unwrap();
                    // Held across an await: another task interleaves here.
                    hold_rx.await.unwrap();
                }
            });
            held_rx.await.unwrap();
            let other = tokio::task::spawn_local({
                let gate = gate.clone();
                async move {
                    // Same ThreadId as the owner, but not a re-entry.
                    assert!(!gate.held_by_current());
                    assert!(gate.try_enter().is_err());
                    let _guard = gate.enter().await;
                    assert!(gate.held_by_current());
                }
            });
            tokio::task::yield_now().await;
            assert!(!other.is_finished(), "the second task waits for the owner");
            hold_tx.send(()).unwrap();
            owner.await.unwrap();
            other.await.unwrap();
            assert_eq!(gate.holder(), None);
        });
    }
}
