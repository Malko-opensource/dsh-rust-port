//! An update lease closes Host admission and waits for existing work to drain.
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

#[path = "update_admission_contract.rs"]
mod source;

#[derive(Default)]
struct State {
    stopped: bool,
    lock: Option<u64>,
    generation: u64,
}

#[derive(Default)]
pub struct Admission {
    state: Mutex<State>,
    calls: watch::Sender<usize>,
}

pub struct RequestLease(watch::Sender<usize>);
impl Drop for RequestLease {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}

pub struct UpdateLease {
    admission: Arc<Admission>,
    generation: u64,
}

impl Admission {
    pub fn enter(&self) -> Option<RequestLease> {
        let state = self.state.lock().unwrap();
        if state.stopped || state.lock.is_some() {
            return None;
        }
        self.calls.send_modify(|count| *count += 1);
        Some(RequestLease(self.calls.clone()))
    }

    pub fn begin_update(self: &Arc<Self>) -> Result<UpdateLease, &'static str> {
        let mut state = self.state.lock().unwrap();
        if state.stopped {
            return Err(source::STOPPING);
        }
        state.generation = state.generation.wrapping_add(1);
        state.lock = Some(state.generation);
        Ok(UpdateLease {
            admission: self.clone(),
            generation: state.generation,
        })
    }

    pub fn stop(&self) {
        self.state.lock().unwrap().stopped = true;
    }

    pub async fn drain(&self) {
        let _ = self
            .calls
            .subscribe()
            .wait_for(|count| *count == 0)
            .await
            .expect("the Host owns the admission counter");
    }
}

impl UpdateLease {
    pub async fn drain(&self) -> Result<(), &'static str> {
        self.admission.drain().await;
        let state = self.admission.state.lock().unwrap();
        if state.stopped {
            return Err(source::STOPPING);
        }
        if state.lock != Some(self.generation) {
            return Err(source::SUPERSEDED);
        }
        Ok(())
    }
}

impl Drop for UpdateLease {
    fn drop(&mut self) {
        let mut state = self.admission.state.lock().unwrap();
        if state.lock == Some(self.generation) {
            state.lock = None;
        }
    }
}

pub(crate) const TASKS_STOPPING: &str = source::STOPPING;
pub(crate) const TASKS_UNAVAILABLE: &str = source::UNAVAILABLE;

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "update admission is verified on Windows")]
    async fn locked_requests_drain_and_unlock_without_reopening_a_stopped_host() {
        let admission = Arc::new(Admission::default());
        let request = admission.enter().unwrap();
        let update = admission.begin_update().unwrap();
        assert!(admission.enter().is_none());
        {
            let mut drain = std::pin::pin!(update.drain());
            assert!(
                std::future::poll_fn(|context| std::task::Poll::Ready(
                    drain.as_mut().poll(context).is_pending()
                ))
                .await
            );
            drop(request);
            assert_eq!(drain.await, Ok(()));
        }
        let latest = admission.begin_update().unwrap();
        assert_eq!(update.drain().await, Err(source::SUPERSEDED));
        drop(update);
        assert!(admission.enter().is_none());
        drop(latest);
        assert!(admission.enter().is_some());
        let stopped = admission.begin_update().unwrap();
        admission.stop();
        assert_eq!(stopped.drain().await, Err(source::STOPPING));
        drop(stopped);
        assert!(admission.enter().is_none());
    }
}
