use super::{
    cancelled,
    images::{ImageWorkers, Job},
    LocalAttachments, StoreFailure,
};
use crate::{
    atomic_write::{AbortReason, AbortSignal},
    raster::{
        self,
        request::{self, RequestImage, ResizePolicy, Target},
    },
    read_image::AttachmentRef,
};
use std::{
    collections::HashMap,
    fmt, io,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tokio::sync::watch;

pub type RequestResult = std::result::Result<Arc<RequestImage>, Arc<StoreFailure>>;
pub(super) struct Requests {
    cache: PathBuf,
    policy: ResizePolicy,
    active: Mutex<HashMap<String, Arc<Operation>>>,
}
struct Listeners {
    count: usize,
    settled: bool,
}
struct Operation {
    signal: AbortSignal,
    listeners: Mutex<Listeners>,
    finished: watch::Sender<Option<RequestResult>>,
}
// A non-Error reason crosses the JS promise boundary as an Error with the
// original rejection retained as its cause.
#[derive(Debug)]
pub struct RequestCancelled {
    pub cause: AbortReason,
}
impl fmt::Display for RequestCancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Attachment request cancelled with a non-Error reason.")
    }
}
impl std::error::Error for RequestCancelled {}
fn cancellation(reason: AbortReason) -> AbortReason {
    if reason.is_error {
        return reason;
    }
    let error = RequestCancelled { cause: reason };
    AbortReason {
        message: error.to_string(),
        value: Arc::new(error),
        is_error: true,
    }
}
impl Operation {
    fn new() -> Self {
        Self {
            signal: AbortSignal::default(),
            listeners: Mutex::new(Listeners {
                count: 0,
                settled: false,
            }),
            finished: watch::channel(None).0,
        }
    }
    fn listen(&self) -> bool {
        let mut listeners = self.listeners.lock().unwrap();
        if self.signal.reason().is_some() {
            return false;
        }
        listeners.count += 1;
        true
    }
    fn finish(&self, result: RequestResult) {
        self.listeners.lock().unwrap().settled = true;
        self.finished.send_replace(Some(result));
    }
}
struct Registration {
    operation: Arc<Operation>,
    released: std::sync::atomic::AtomicBool,
}
impl Registration {
    fn release(&self, reason: Option<&AbortReason>) -> bool {
        let mut state = self.operation.listeners.lock().unwrap();
        if self
            .released
            .swap(true, std::sync::atomic::Ordering::Relaxed)
        {
            return false;
        }
        state.count -= 1;
        if state.settled {
            return false;
        }
        if state.count == 0 {
            if let Some(reason) = reason {
                self.operation
                    .signal
                    .abort_reason(cancellation(reason.clone()));
            }
        }
        true
    }
}
struct Listener(Arc<Registration>);
impl Listener {
    async fn wait(self, signal: Option<&AbortSignal>) -> RequestResult {
        let mut receiver = self.0.operation.finished.subscribe();
        let complete = async move {
            loop {
                if let Some(result) = receiver.borrow_and_update().as_ref() {
                    return result.clone();
                }
                receiver.changed().await.expect("listener holds operation");
            }
        };
        let Some(signal) = signal else {
            return complete.await;
        };
        let (aborted, cancellation_event) = tokio::sync::oneshot::channel();
        let registration = self.0.clone();
        let _subscription = signal.on_abort(move |reason| {
            if registration.release(Some(&reason)) {
                let _ = aborted.send(cancellation(reason));
            }
        });
        tokio::pin!(complete);
        tokio::select! {biased;
            event=cancellation_event=>match event{Ok(reason)=>Err(Arc::new(StoreFailure::Aborted(reason))),Err(_)=>complete.await},
            result=&mut complete=>result,
        }
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        self.0.release(None);
    }
}
impl LocalAttachments {
    pub fn with_request_settings(
        root: PathBuf,
        cache: PathBuf,
        settings: raster::Settings,
        concurrency: usize,
        policy: ResizePolicy,
    ) -> io::Result<Self> {
        let requests = Requests {
            cache,
            policy: policy.validate()?,
            active: Mutex::default(),
        };
        Ok(Self {
            root,
            images: Arc::new(ImageWorkers::new(settings, concurrency)?),
            requests: Arc::new(requests),
        })
    }
    pub async fn read_image_request(
        &self,
        reference: AttachmentRef,
        target: Target,
        signal: Option<&AbortSignal>,
    ) -> RequestResult {
        cancelled(signal).map_err(Arc::new)?;
        let id = request::variant_id(&reference, &target, self.requests.policy);
        let key = String::from_utf16_lossy(&id.value().0);
        let listener = {
            let mut active = self.requests.active.lock().unwrap();
            let operation = match active.get(&key).filter(|op| op.listen()) {
                Some(current) => current.clone(),
                None => {
                    let op = Arc::new(Operation::new());
                    op.listen();
                    active.insert(key.clone(), op.clone());
                    let worker_op = op.clone();
                    let store = self.clone();
                    let job: Job = Box::new(move |_, slot| {
                        let calculate = || {
                            let source =
                                store.read_stored_blocking(reference, Some(&worker_op.signal))?;
                            request::read_request_image(
                                &store.requests.cache,
                                source,
                                &target,
                                store.requests.policy,
                                Some(&worker_op.signal),
                            )
                        };
                        let result =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(calculate))
                                .unwrap_or_else(|_| {
                                    Err(io::Error::other("Image worker panicked").into())
                                });
                        drop(slot);
                        worker_op.finish(
                            result
                                .map(Arc::new)
                                .map_err(super::compression::normalize)
                                .map_err(Arc::new),
                        );
                        let mut active = store.requests.active.lock().unwrap();
                        if active
                            .get(&key)
                            .is_some_and(|current| Arc::ptr_eq(current, &worker_op))
                        {
                            active.remove(&key);
                        }
                    });
                    self.images.enqueue([job]);
                    op
                }
            };
            Listener(Arc::new(Registration {
                operation,
                released: false.into(),
            }))
        };
        listener.wait(signal).await
    }
}

#[cfg(test)]
#[path = "request_cases.rs"]
mod cases;
