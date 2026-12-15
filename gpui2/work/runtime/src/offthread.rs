//! The only sanctioned doors off the runtime thread (thread policy, layer A).
//!
//! `runtime/clippy.toml` disallows `std::thread::spawn`,
//! `std::thread::Builder::spawn`, `tokio::task::spawn_blocking`,
//! `tokio::runtime::Runtime::new`, `Builder::new_multi_thread` and
//! `Handle::block_on` everywhere but here, `mailbox.rs` and `host_thread.rs`.
//! Code that needs another thread goes through one of these doors:
//!
//! - [`blocking`]: a blocking or CPU-heavy closure on the blocking pool; its
//!   value comes back to the awaiting task. The closure captures plain data
//!   (paths, bytes, settings), never host handles.
//! - [`thread`]: a long-lived OS-side loop (a watcher, a process pump, a wire
//!   runtime). It receives a [`Mailbox`] and reaches host state only by
//!   posting jobs to it.
//!
//! Both mark their thread foreign, so a host entry point reached from it
//! fails [`debug_assert_host_thread!`](crate::debug_assert_host_thread) in
//! debug builds. Layer C (host handles `!Send`) will make such a capture a
//! compile error.
#![allow(clippy::disallowed_methods)]

use std::future::Future;

use crate::mailbox::Mailbox;

/// Run `f` on the blocking pool and await its value. The job starts when the
/// future is first polled (inside a tokio runtime). A panic in `f` resumes in
/// the awaiting task, as a synchronous call would. The job may not wait on a
/// [`Mailbox`] reply ([`crate::mailbox::Reply::wait`] panics there): pass the
/// host facts in and apply the result after the await.
pub fn blocking<F, T>(f: F) -> impl Future<Output = T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    // Started on first poll, inside the awaiting task's runtime.
    async move {
        let task = tokio::task::spawn_blocking(move || {
            let _foreign = crate::host_thread::blocking_job_scope();
            f()
        });
        match task.await {
            Ok(value) => value,
            Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
            Err(error) => panic!("offthread::blocking: the job did not run: {error}"),
        }
    }
}

/// Start a named OS thread running `f` with `mailbox`, its only way back to
/// host state.
pub fn thread<F, T>(
    name: impl Into<String>,
    mailbox: Mailbox,
    f: F,
) -> std::io::Result<std::thread::JoinHandle<T>>
where
    F: FnOnce(Mailbox) -> T + Send + 'static,
    T: Send + 'static,
{
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            crate::host_thread::mark_foreign();
            f(mailbox)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn blocking_returns_the_value_from_a_foreign_thread() {
        let (value, verdict) = runtime().block_on(blocking(|| {
            (21 * 2, crate::host_thread::violation())
        }));
        assert_eq!(value, 42);
        assert!(verdict.is_some(), "the pool thread is foreign while the job runs");
    }

    #[test]
    fn a_panic_in_blocking_resumes_in_the_caller() {
        let result = std::panic::catch_unwind(|| {
            runtime().block_on(blocking(|| -> u8 { panic!("blocking job fails") }))
        });
        let payload = result.unwrap_err();
        assert_eq!(payload.downcast_ref::<&str>(), Some(&"blocking job fails"));
    }

    #[test]
    fn a_door_thread_is_foreign_and_named() {
        let (mailbox, _lane) = crate::mailbox::mailbox("door");
        let handle = thread("dsh-door-test", mailbox, |mailbox| {
            (
                std::thread::current().name().map(str::to_owned),
                crate::host_thread::role(),
                mailbox.is_open(),
            )
        })
        .unwrap();
        let (name, role, open) = handle.join().unwrap();
        assert_eq!(name.as_deref(), Some("dsh-door-test"));
        assert_eq!(role, crate::host_thread::Role::Foreign);
        assert!(open);
    }

    #[test]
    fn a_host_entry_point_reached_from_a_door_thread_panics() {
        let (mailbox, _lane) = crate::mailbox::mailbox("door-violation");
        let handle = thread("dsh-door-violation", mailbox, |_| {
            if let Some(reason) = crate::host_thread::violation() {
                crate::host_thread::report("door test", &reason, crate::host_thread::Mode::Panic);
            }
        })
        .unwrap();
        assert!(handle.join().is_err());
    }
}
