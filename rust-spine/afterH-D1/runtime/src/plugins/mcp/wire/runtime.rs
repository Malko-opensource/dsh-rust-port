//! The MCP thread: one process-wide OS thread that drives a current-thread
//! Tokio runtime for every MCP connection, probe, timer and transport. The
//! host's own runtime may be blocked in a plugin `apply`, so MCP work never
//! runs on it; callers reach this runtime through [`spawn`] and await the
//! returned handle (a Tokio join handle works from any runtime).
use std::future::Future;
use std::sync::LazyLock;
use tokio::runtime::Handle;

static HANDLE: LazyLock<Handle> = LazyLock::new(|| {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("dsh-mcp".into())
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("MCP runtime");
            sender.send(runtime.handle().clone()).expect("MCP runtime handle");
            runtime.block_on(std::future::pending::<()>());
        })
        .expect("MCP thread");
    receiver.recv().expect("MCP runtime handle")
});

/// The MCP runtime's handle.
pub fn handle() -> &'static Handle {
    &HANDLE
}

/// Run `future` on the MCP thread.
pub fn spawn<F>(future: F) -> tokio::task::JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    HANDLE.spawn(future)
}

/// Run `future` on the MCP thread and wait for it from any thread that is
/// not the MCP thread itself (a plugin `apply`, a test).
pub fn block_on<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let (sender, receiver) = std::sync::mpsc::channel();
    HANDLE.spawn(async move {
        let _ = sender.send(future.await);
    });
    receiver.recv().expect("MCP task completed")
}

/// Await `future` running on the MCP thread from any async context.
pub async fn run<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    match spawn(future).await {
        Ok(value) => value,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}
