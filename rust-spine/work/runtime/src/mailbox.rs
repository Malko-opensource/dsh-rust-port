//! The only way a foreign thread reaches host state (thread policy, layer B).
//!
//! A [`Mailbox`] is `Send + Clone`: watcher callbacks, process pumps, MCP's
//! wire thread and desktop pool threads hold one and post jobs to it. The
//! paired [`MailboxLoop`] runs on the runtime thread (a task of the main
//! current_thread runtime, or a `spawn_local` on its `LocalSet`) and runs the
//! jobs one at a time in arrival order, each with `&HostCx`, the host state.
//! This is the port's form of libuv handing a result back to the Node loop.
//!
//! - [`Mailbox::post`] queues a job and returns at once.
//! - [`Mailbox::request`] queues a job that returns a value; the returned
//!   [`Reply`] is a future for async callers and has [`Reply::wait`] for
//!   blocking callers (desktop pool threads). Never `wait` on the runtime
//!   thread itself: the job could never run (debug builds panic).
//! - [`Mailbox::shutdown`] closes the mailbox: jobs queued before it still
//!   run, every later post or request is refused loudly (an error to the
//!   caller and a line on stderr), and the loop returns once it reaches the
//!   shutdown mark. Dropping the loop without a shutdown refuses the jobs it
//!   never ran and every later post the same way.
//! - A panicking job is reported on stderr (and to its requester) and the
//!   loop goes on with the next job.
#![allow(clippy::disallowed_methods)]

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::marker::PhantomData;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};

use tokio::sync::{mpsc, oneshot};

use crate::plugin_host::Context;

/// Host state as a mailbox job sees it. It exists only on the runtime thread
/// (`!Send`, `!Sync`), so it may hold `Rc` values and host handles that will
/// become `!Send` with layer C.
pub struct HostCx {
    /// The application's root context: services (`ctx.get`), the agents and
    /// tool registries, event dispatch.
    context: Option<Context>,
    /// Host handles that live outside the plugin-host context (the desktop's
    /// `LiveSqliteSessions`, `LiveAgents`, `HostStreams`, `LocalJobs`;
    /// schedule targets), one per type.
    values: RefCell<HashMap<TypeId, Box<dyn Any>>>,
    _host_only: PhantomData<*const ()>,
}

impl HostCx {
    /// Host state around the application's root context, if there is one.
    pub fn new(context: Option<Context>) -> Self {
        crate::debug_assert_host_thread!();
        HostCx {
            context,
            values: RefCell::default(),
            _host_only: PhantomData,
        }
    }

    /// The application's root context.
    pub fn context(&self) -> Option<&Context> {
        self.context.as_ref()
    }

    /// Register a host handle (typically an `Arc<..>` or `Rc<..>`); it
    /// replaces an earlier one of the same type.
    pub fn insert<T: Clone + 'static>(&self, value: T) {
        self.values
            .borrow_mut()
            .insert(TypeId::of::<T>(), Box::new(value));
    }

    /// A registered host handle.
    pub fn get<T: Clone + 'static>(&self) -> Option<T> {
        self.values
            .borrow()
            .get(&TypeId::of::<T>())
            .and_then(|value| value.downcast_ref::<T>())
            .cloned()
    }
}

type Job = Box<dyn FnOnce(&HostCx) + Send + 'static>;

enum Envelope {
    Job(Job),
    Shutdown,
}

struct Shared {
    name: String,
    /// Set by shutdown (or the loop's end). Held across the check and the
    /// send in `enqueue`, so a job is either queued before the shutdown mark
    /// (and runs) or refused; never accepted and then dropped.
    closed: std::sync::Mutex<bool>,
    /// Set once the loop has stopped (returned or dropped).
    stopped: std::sync::Mutex<bool>,
    stopped_cv: std::sync::Condvar,
    stopped_notify: tokio::sync::Notify,
    /// Futures started by `request_async` that have not finished.
    tasks: tokio::sync::watch::Sender<usize>,
}

/// Counts one `request_async` future while it lives.
struct TaskGuard(Arc<Shared>);

impl Drop for TaskGuard {
    fn drop(&mut self) {
        self.0.tasks.send_modify(|count| *count -= 1);
    }
}

impl Shared {
    fn lock_closed(&self) -> std::sync::MutexGuard<'_, bool> {
        self.closed.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// The sending side: `Send + Clone`, usable from any thread.
#[derive(Clone)]
pub struct Mailbox {
    sender: mpsc::UnboundedSender<Envelope>,
    shared: Arc<Shared>,
}

/// The receiving side; [`MailboxLoop::run`] drives it on the runtime thread.
pub struct MailboxLoop {
    receiver: mpsc::UnboundedReceiver<Envelope>,
    shared: Arc<Shared>,
    finished: bool,
}

/// Why a job did not run or did not answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailboxError {
    /// Posted after the mailbox shut down, or never run because the loop
    /// stopped first.
    Refused { mailbox: String },
    /// The job panicked; the message is the panic payload when it is text.
    Panicked { mailbox: String, message: String },
}

impl std::fmt::Display for MailboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MailboxError::Refused { mailbox } => {
                write!(f, "mailbox {mailbox}: job refused, the runtime loop has shut down")
            }
            MailboxError::Panicked { mailbox, message } => {
                write!(f, "mailbox {mailbox}: job panicked: {message}")
            }
        }
    }
}

impl std::error::Error for MailboxError {}

/// A new mailbox named `name` (used in diagnostics) and its loop.
pub fn mailbox(name: impl Into<String>) -> (Mailbox, MailboxLoop) {
    let (sender, receiver) = mpsc::unbounded_channel();
    let shared = Arc::new(Shared {
        name: name.into(),
        closed: std::sync::Mutex::new(false),
        stopped: std::sync::Mutex::new(false),
        stopped_cv: std::sync::Condvar::new(),
        stopped_notify: tokio::sync::Notify::new(),
        tasks: tokio::sync::watch::channel(0).0,
    });
    (
        Mailbox {
            sender,
            shared: shared.clone(),
        },
        MailboxLoop {
            receiver,
            shared,
            finished: false,
        },
    )
}

impl Mailbox {
    /// Queue `job` for the runtime thread. Refused (loudly) after shutdown.
    pub fn post(&self, job: impl FnOnce(&HostCx) + Send + 'static) -> Result<(), MailboxError> {
        self.enqueue(Box::new(job))
    }

    fn enqueue(&self, job: Job) -> Result<(), MailboxError> {
        let closed = self.shared.lock_closed();
        if *closed {
            drop(closed);
            return Err(self.refuse());
        }
        let sent = self.sender.send(Envelope::Job(job));
        drop(closed);
        sent.map_err(|_| self.refuse())
    }

    /// Queue `job` and get its result back: await the [`Reply`], or block on
    /// it with [`Reply::wait`] from a foreign thread.
    pub fn request<T: Send + 'static>(
        &self,
        job: impl FnOnce(&HostCx) -> T + Send + 'static,
    ) -> Reply<T> {
        let (answer, receiver) = oneshot::channel();
        let name = self.shared.name.clone();
        let posted = self.post(move |cx| {
            let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| job(cx)));
            let _ = answer.send(outcome.map_err(|payload| MailboxError::Panicked {
                mailbox: name,
                message: panic_message(payload.as_ref()),
            }));
        });
        Reply {
            state: match posted {
                Ok(()) => ReplyState::Pending(receiver, self.shared.name.clone()),
                Err(error) => ReplyState::Failed(Some(error)),
            },
        }
    }

    /// Close the mailbox: jobs queued so far still run, later ones are
    /// refused, and the loop returns once it has run the queued ones.
    pub fn shutdown(&self) {
        let mut closed = self.shared.lock_closed();
        if !*closed {
            *closed = true;
            let _ = self.sender.send(Envelope::Shutdown);
        }
    }

    /// Like [`Mailbox::request`] for host work that awaits: `job` runs on
    /// the runtime thread and returns a future (it may hold host handles,
    /// it need not be `Send`), which the loop starts with `spawn_local`; the
    /// [`Reply`] answers when that future completes (`Panicked` if `job` or
    /// the future panics). The job itself polls the future to its first
    /// `.await`, so that part runs before the next job (Node runs an async
    /// function that far before the next message); the rest runs as a
    /// `spawn_local` task and does not hold later jobs back. The loop must
    /// run inside a `LocalSet` (else the reply is `Panicked` with a message
    /// saying so).
    pub fn request_async<T, Fut>(
        &self,
        job: impl FnOnce(&HostCx) -> Fut + Send + 'static,
    ) -> Reply<T>
    where
        T: Send + 'static,
        Fut: Future<Output = T> + 'static,
    {
        let (answer, receiver) = oneshot::channel();
        let name = self.shared.name.clone();
        let shared = self.shared.clone();
        let posted = self.enqueue(Box::new(move |cx: &HostCx| {
            let panicked = |payload: Box<dyn Any + Send>| MailboxError::Panicked {
                mailbox: name.clone(),
                message: panic_message(payload.as_ref()),
            };
            let future = match std::panic::catch_unwind(AssertUnwindSafe(|| job(cx))) {
                Ok(future) => future,
                Err(payload) => {
                    let _ = answer.send(Err(panicked(payload)));
                    return;
                }
            };
            // Run the future to its first await inside this job, before the
            // next job (Node runs an async function that far before the next
            // message). The no-op waker is fine: a spawned task is always
            // polled once, which registers the task's own waker.
            let mut future = Box::pin(CatchUnwind(Box::pin(future)));
            let mut first = TaskContext::from_waker(std::task::Waker::noop());
            match future.as_mut().poll(&mut first) {
                Poll::Ready(outcome) => {
                    let _ = answer.send(outcome.map_err(panicked));
                }
                Poll::Pending => {
                    let answer = Arc::new(std::sync::Mutex::new(Some(answer)));
                    let task_answer = answer.clone();
                    let task_name = name.clone();
                    shared.tasks.send_modify(|count| *count += 1);
                    let guard = TaskGuard(shared.clone());
                    let spawned = std::panic::catch_unwind(AssertUnwindSafe(|| {
                        tokio::task::spawn_local(async move {
                            let _guard = guard;
                            let outcome = future.await;
                            if let Some(answer) = task_answer.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() {
                                let _ = answer.send(outcome.map_err(|payload| MailboxError::Panicked {
                                    mailbox: task_name,
                                    message: panic_message(payload.as_ref()),
                                }));
                            }
                        })
                    }));
                    if spawned.is_err() {
                        if let Some(answer) = answer.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() {
                            let _ = answer.send(Err(MailboxError::Panicked {
                                mailbox: name.clone(),
                                message: "request_async needs the mailbox loop to run inside a tokio LocalSet".into(),
                            }));
                        }
                    }
                }
            }
        }));
        Reply {
            state: match posted {
                Ok(()) => ReplyState::Pending(receiver, self.shared.name.clone()),
                Err(error) => ReplyState::Failed(Some(error)),
            },
        }
    }

    /// Wait (async) until every future started by [`Mailbox::request_async`]
    /// has finished (or was dropped). The launcher joins them after root
    /// disposal, so none outlives the runtime (spine7 review).
    pub async fn tasks_settled(&self) {
        let mut tasks = self.shared.tasks.subscribe();
        let _ = tasks.wait_for(|count| *count == 0).await;
    }

    /// Wait (async) until the loop has stopped: after [`Mailbox::shutdown`]
    /// once the queued jobs ran, or when the loop was dropped. Futures
    /// started by [`Mailbox::request_async`] may still be running.
    pub async fn stopped(&self) {
        loop {
            let notified = self.shared.stopped_notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if *self.shared.stopped.lock().unwrap_or_else(std::sync::PoisonError::into_inner) {
                return;
            }
            notified.await;
        }
    }

    /// Block a foreign thread (the desktop UI thread at quit) until the
    /// loop has stopped. Panics on the host thread, which would deadlock.
    pub fn wait_stopped(&self) {
        if crate::host_thread::is_host_thread() {
            panic!("Mailbox::wait_stopped on the runtime thread would deadlock");
        }
        let mut stopped = self.shared.stopped.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while !*stopped {
            stopped = self
                .shared
                .stopped_cv
                .wait(stopped)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    /// Whether the mailbox still accepts jobs.
    pub fn is_open(&self) -> bool {
        !*self.shared.lock_closed() && !self.sender.is_closed()
    }

    fn refuse(&self) -> MailboxError {
        let error = MailboxError::Refused {
            mailbox: self.shared.name.clone(),
        };
        eprintln!("dsh: {error}");
        error
    }
}

impl MailboxLoop {
    /// Run jobs in arrival order with `cx` until [`Mailbox::shutdown`] (or
    /// until every `Mailbox` is dropped). Must run on the runtime thread.
    pub async fn run(mut self, cx: HostCx) {
        crate::debug_assert_host_thread!();
        while let Some(envelope) = self.receiver.recv().await {
            match envelope {
                Envelope::Job(job) => self.run_one(job, &cx),
                Envelope::Shutdown => break,
            }
        }
        self.close();
    }

    fn run_one(&self, job: Job, cx: &HostCx) {
        crate::debug_assert_host_thread!();
        if let Err(payload) = std::panic::catch_unwind(AssertUnwindSafe(|| job(cx))) {
            eprintln!(
                "dsh: mailbox {}: job panicked: {}",
                self.shared.name,
                panic_message(payload.as_ref())
            );
        }
    }

    /// Refuse what is still queued (posted at or after shutdown) and every
    /// later post.
    fn close(&mut self) {
        self.finished = true;
        *self.shared.lock_closed() = true;
        self.receiver.close();
        let mut refused = 0usize;
        while let Ok(envelope) = self.receiver.try_recv() {
            if let Envelope::Job(job) = envelope {
                // Dropping the job drops a request's answer: its Reply fails
                // with Refused.
                drop(job);
                refused += 1;
            }
        }
        if refused > 0 {
            eprintln!(
                "dsh: mailbox {}: {refused} job(s) refused, the runtime loop has shut down",
                self.shared.name
            );
        }
        *self.shared.stopped.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = true;
        self.shared.stopped_cv.notify_all();
        self.shared.stopped_notify.notify_waiters();
    }
}

impl Drop for MailboxLoop {
    fn drop(&mut self) {
        if !self.finished {
            self.close();
        }
    }
}

enum ReplyState<T> {
    Pending(oneshot::Receiver<Result<T, MailboxError>>, String),
    Failed(Option<MailboxError>),
}

/// The answer of [`Mailbox::request`].
#[must_use = "a Reply does nothing unless awaited or waited on"]
pub struct Reply<T> {
    state: ReplyState<T>,
}

impl<T> Reply<T> {
    /// Block the current (foreign) thread until the job answers. Never call
    /// it on the runtime thread: the job would wait behind this call.
    pub fn wait(self) -> Result<T, MailboxError> {
        if crate::host_thread::is_host_thread() {
            panic!("Reply::wait on the runtime thread would deadlock; await the Reply instead");
        }
        if crate::host_thread::in_blocking_job() {
            panic!("Reply::wait inside offthread::blocking: the job's awaiting task may hold up the mailbox; pass host facts in and apply the result after the await");
        }
        match self.state {
            ReplyState::Failed(error) => Err(error.expect("reply already taken")),
            ReplyState::Pending(receiver, mailbox) => receiver
                .blocking_recv()
                .unwrap_or(Err(MailboxError::Refused { mailbox })),
        }
    }
}

impl<T> Future for Reply<T> {
    type Output = Result<T, MailboxError>;

    fn poll(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        match &mut this.state {
            ReplyState::Failed(error) => {
                Poll::Ready(Err(error.take().expect("reply polled after completion")))
            }
            ReplyState::Pending(receiver, mailbox) => match Pin::new(receiver).poll(cx) {
                Poll::Ready(Ok(answer)) => Poll::Ready(answer),
                Poll::Ready(Err(_)) => Poll::Ready(Err(MailboxError::Refused {
                    mailbox: mailbox.clone(),
                })),
                Poll::Pending => Poll::Pending,
            },
        }
    }
}

/// Resolves to the future's output, or to the panic payload if polling it
/// panicked.
struct CatchUnwind<F>(Pin<Box<F>>);

impl<F: Future> Future for CatchUnwind<F> {
    type Output = Result<F::Output, Box<dyn Any + Send>>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
        let future = self.0.as_mut();
        match std::panic::catch_unwind(AssertUnwindSafe(|| future.poll(cx))) {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(value)) => Poll::Ready(Ok(value)),
            Err(payload) => Poll::Ready(Err(payload)),
        }
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-text panic payload".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    /// Run `body` as the host: a test thread that entered, a current_thread
    /// runtime and a LocalSet, like the dsh main loop.
    fn host<F: Future<Output = ()>>(body: impl FnOnce() -> F + Send + 'static) {
        std::thread::Builder::new()
            .name("mailbox::tests::host".into())
            .spawn(move || {
                crate::host_thread::enter();
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                tokio::task::LocalSet::new().block_on(&runtime, body());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    type Seen = Rc<RefCell<Vec<u32>>>;

    fn seen(cx: &HostCx) -> Seen {
        cx.get::<Seen>().expect("registered")
    }

    #[test]
    fn jobs_run_on_the_host_thread_in_arrival_order() {
        host(|| async {
            let (mailbox, lane) = mailbox("order");
            let cx = HostCx::new(None);
            let record: Seen = Rc::default();
            cx.insert(record.clone());
            let poster = crate::offthread::thread("mailbox-order", mailbox.clone(), |mailbox| {
                for i in 0..200 {
                    mailbox
                        .post(move |cx| {
                            crate::debug_assert_host_thread!();
                            seen(cx).borrow_mut().push(i);
                        })
                        .unwrap();
                }
                let total = mailbox.request(|cx| seen(cx).borrow().len()).wait().unwrap();
                mailbox.shutdown();
                total
            })
            .unwrap();
            lane.run(cx).await;
            assert_eq!(poster.join().unwrap(), 200);
            assert_eq!(*record.borrow(), (0..200).collect::<Vec<_>>());
        });
    }

    #[test]
    fn an_async_request_answers_through_the_loop() {
        host(|| async {
            let (mailbox, lane) = mailbox("async");
            let cx = HostCx::new(None);
            cx.insert(Seen::default());
            let running = tokio::task::spawn_local(lane.run(cx));
            mailbox.post(|cx| seen(cx).borrow_mut().push(7)).unwrap();
            let answer = mailbox.request(|cx| seen(cx).borrow().clone()).await;
            assert_eq!(answer, Ok(vec![7]));
            mailbox.shutdown();
            running.await.unwrap();
        });
    }

    #[test]
    fn jobs_after_shutdown_are_refused_and_earlier_ones_still_run() {
        host(|| async {
            let (mailbox, lane) = mailbox("shutdown");
            let cx = HostCx::new(None);
            let record: Seen = Rc::default();
            cx.insert(record.clone());
            mailbox.post(|cx| seen(cx).borrow_mut().push(1)).unwrap();
            let before = mailbox.request(|cx| seen(cx).borrow().len());
            mailbox.shutdown();
            assert!(!mailbox.is_open());
            let refused = mailbox.post(|cx| seen(cx).borrow_mut().push(2));
            assert_eq!(
                refused,
                Err(MailboxError::Refused {
                    mailbox: "shutdown".into()
                })
            );
            let after = mailbox.request(|_| ()).await;
            assert!(matches!(after, Err(MailboxError::Refused { .. })));
            lane.run(cx).await;
            assert_eq!(before.await, Ok(1));
            assert_eq!(*record.borrow(), vec![1]);
            // A clone made later is closed as well.
            assert!(mailbox.clone().post(|_| ()).is_err());
        });
    }

    #[test]
    fn a_dropped_loop_refuses_queued_and_later_jobs() {
        let (mailbox, lane) = mailbox("dropped");
        let pending = mailbox.request(|_| 1);
        drop(lane);
        assert!(matches!(pending.wait(), Err(MailboxError::Refused { .. })));
        assert!(mailbox.post(|_| ()).is_err());
        assert!(!mailbox.is_open());
    }

    #[test]
    fn a_panicking_job_does_not_stop_the_loop() {
        host(|| async {
            let (mailbox, lane) = mailbox("panics");
            let cx = HostCx::new(None);
            let record: Seen = Rc::default();
            cx.insert(record.clone());
            mailbox.post(|_| panic!("first job fails")).unwrap();
            mailbox.post(|cx| seen(cx).borrow_mut().push(2)).unwrap();
            let failed = mailbox.request(|_| -> u32 { panic!("requested job fails") });
            let after = mailbox.request(|cx| seen(cx).borrow().clone());
            mailbox.shutdown();
            lane.run(cx).await;
            assert_eq!(
                failed.await,
                Err(MailboxError::Panicked {
                    mailbox: "panics".into(),
                    message: "requested job fails".into()
                })
            );
            assert_eq!(after.await, Ok(vec![2]));
            assert_eq!(*record.borrow(), vec![2]);
        });
    }

    /// spine7 review: the launcher can join request_async futures; a
    /// pending one holds `tasks_settled` until it ends.
    #[test]
    fn tasks_settled_waits_for_running_async_requests() {
        host(|| async {
            let (mailbox, lane) = mailbox("tasks");
            let running = tokio::task::spawn_local(lane.run(HostCx::new(None)));
            let (release, released) = oneshot::channel::<()>();
            let finished = Rc::new(std::cell::Cell::new(false));
            let flag = Arc::new(AtomicFlag::default());
            let done = flag.clone();
            let reply = mailbox.request_async(move |_| async move {
                released.await.unwrap();
                done.0.store(true, std::sync::atomic::Ordering::SeqCst);
            });
            mailbox.shutdown();
            mailbox.stopped().await;
            let settled = {
                let mailbox = mailbox.clone();
                let finished = finished.clone();
                tokio::task::spawn_local(async move {
                    mailbox.tasks_settled().await;
                    finished.set(true);
                })
            };
            tokio::task::yield_now().await;
            assert!(!finished.get(), "settled while a request_async future runs");
            release.send(()).unwrap();
            settled.await.unwrap();
            assert!(flag.0.load(std::sync::atomic::Ordering::SeqCst));
            assert_eq!(reply.await, Ok(()));
            running.await.unwrap();
        });
    }

    #[derive(Default)]
    struct AtomicFlag(std::sync::atomic::AtomicBool);

    #[test]
    fn an_async_request_runs_a_local_future_and_answers_when_it_ends() {
        host(|| async {
            let (mailbox, lane) = mailbox("async-job");
            let cx = HostCx::new(None);
            let record: Seen = Rc::default();
            cx.insert(record.clone());
            let running = tokio::task::spawn_local(lane.run(cx));
            let (release, released) = oneshot::channel::<()>();
            let slow = mailbox.request_async(move |cx| {
                let record = seen(cx);
                async move {
                    record.borrow_mut().push(10);
                    released.await.unwrap();
                    record.borrow_mut().push(1);
                    record.borrow().len()
                }
            });
            // The future's synchronous prefix ran before the next job, and
            // that job is not held back by the rest of it.
            mailbox.post(|cx| seen(cx).borrow_mut().push(20)).unwrap();
            assert_eq!(mailbox.request(|cx| seen(cx).borrow().clone()).await, Ok(vec![10, 20]));
            release.send(()).unwrap();
            assert_eq!(slow.await, Ok(3));
            let failed = mailbox.request_async(|_| async { panic!("async job fails") });
            assert_eq!(
                failed.await,
                Err::<(), _>(MailboxError::Panicked {
                    mailbox: "async-job".into(),
                    message: "async job fails".into()
                })
            );
            mailbox.shutdown();
            mailbox.stopped().await;
            running.await.unwrap();
            assert_eq!(*record.borrow(), vec![10, 20, 1]);
        });
    }

    #[test]
    fn an_async_prefix_runs_before_the_next_job_even_on_a_busy_local_set() {
        host(|| async {
            let (mailbox, lane) = mailbox("busy");
            let cx = HostCx::new(None);
            let record: Seen = Rc::default();
            cx.insert(record.clone());
            // Many ready tasks: the LocalSet's tick budget no longer reaches a
            // newly spawned task before the loop's next job.
            for _ in 0..200 {
                tokio::task::spawn_local(async {
                    for _ in 0..50 {
                        tokio::task::yield_now().await;
                    }
                });
            }
            let running = tokio::task::spawn_local(lane.run(cx));
            for round in 0..20u32 {
                let reply = mailbox.request_async(move |cx| {
                    let record = seen(cx);
                    async move {
                        record.borrow_mut().push(round * 2);
                        tokio::task::yield_now().await;
                    }
                });
                mailbox.post(move |cx| seen(cx).borrow_mut().push(round * 2 + 1)).unwrap();
                drop(reply);
            }
            let last = mailbox.request(|cx| seen(cx).borrow().clone()).await.unwrap();
            assert_eq!(last, (0..40).collect::<Vec<_>>());
            mailbox.shutdown();
            running.await.unwrap();
        });
    }

    #[test]
    fn a_panicking_async_job_and_a_missing_local_set_answer_panicked() {
        host(|| async {
            let (mailbox, lane) = mailbox("async-panics");
            let running = tokio::task::spawn_local(lane.run(HostCx::new(None)));
            let failed = mailbox.request_async(|_| -> std::future::Ready<()> { panic!("job body fails") });
            assert!(matches!(failed.await, Err(MailboxError::Panicked { message, .. }) if message == "job body fails"));
            mailbox.shutdown();
            running.await.unwrap();
        });
        // A loop driven by block_on without a LocalSet: a future that does
        // not finish in its first poll cannot be started.
        std::thread::Builder::new()
            .name("mailbox::tests::no_local_set".into())
            .spawn(|| {
                crate::host_thread::enter();
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                let (mailbox, lane) = mailbox("no-local-set");
                let ready = mailbox.request_async(|_| async { 5 });
                let pending = mailbox.request_async(|_| async { tokio::task::yield_now().await });
                mailbox.shutdown();
                runtime.block_on(lane.run(HostCx::new(None)));
                assert_eq!(runtime.block_on(ready), Ok(5));
                let error = runtime.block_on(pending).unwrap_err();
                assert!(error.to_string().contains("LocalSet"), "{error}");
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn a_post_racing_shutdown_is_either_run_or_refused() {
        for round in 0..20 {
            let (mailbox, lane) = mailbox("race");
            let ran = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let posters: Vec<_> = (0..4)
                .map(|_| {
                    let mailbox = mailbox.clone();
                    let ran = ran.clone();
                    std::thread::spawn(move || {
                        let mut accepted = 0usize;
                        for _ in 0..500 {
                            let ran = ran.clone();
                            if mailbox
                                .post(move |_| {
                                    ran.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                })
                                .is_ok()
                            {
                                accepted += 1;
                            }
                        }
                        accepted
                    })
                })
                .collect();
            let stopper = {
                let mailbox = mailbox.clone();
                std::thread::spawn(move || {
                    for _ in 0..round * 10 {
                        std::hint::spin_loop();
                    }
                    mailbox.shutdown();
                })
            };
            host(move || async move { lane.run(HostCx::new(None)).await });
            stopper.join().unwrap();
            let accepted: usize = posters.into_iter().map(|p| p.join().unwrap()).sum();
            assert_eq!(accepted, ran.load(std::sync::atomic::Ordering::SeqCst), "round {round}");
        }
    }

    #[test]
    fn waiting_inside_a_blocking_job_is_refused() {
        host(|| async {
            let (mailbox, lane) = mailbox("blocking-wait");
            let running = tokio::task::spawn_local(lane.run(HostCx::new(None)));
            let probe = mailbox.clone();
            let refused = crate::offthread::blocking(move || {
                std::panic::catch_unwind(AssertUnwindSafe(|| probe.request(|_| 1).wait())).is_err()
            })
            .await;
            assert!(refused);
            mailbox.shutdown();
            running.await.unwrap();
        });
    }

    #[test]
    fn a_foreign_thread_can_wait_for_the_loop_to_stop() {
        let (mailbox, lane) = mailbox("stop-ack");
        let waiter = std::thread::spawn({
            let mailbox = mailbox.clone();
            move || mailbox.wait_stopped()
        });
        mailbox.shutdown();
        host(move || async move {
            lane.run(HostCx::new(None)).await;
        });
        waiter.join().unwrap();
        // A loop dropped without running also counts as stopped.
        let (dropped, lane) = super::mailbox("stop-drop");
        drop(lane);
        dropped.wait_stopped();
    }

    #[test]
    fn waiting_on_the_host_thread_is_refused() {
        host(|| async {
            let (mailbox, _lane) = mailbox("self-wait");
            let reply = mailbox.request(|_| ());
            let result = std::panic::catch_unwind(AssertUnwindSafe(|| reply.wait()));
            assert!(result.is_err());
        });
    }

    #[test]
    fn the_mailbox_is_send_and_clone_and_host_cx_is_neither() {
        fn send_clone<T: Send + Sync + Clone>() {}
        send_clone::<Mailbox>();
        // HostCx is !Send: this would not compile.
        // fn send<T: Send>() {} send::<HostCx>();
    }
}
