//! Startup readiness: the shell's first document waits until the
//! workspace was selected for a specific, still-live Host generation, or
//! startup failed, or the shell closed. Toolkit-free; the Tauri shell keeps
//! one per application (`renderer_startup::Startup`).
use std::sync::Arc;
use tokio::sync::watch;

#[derive(Clone, Default)]
pub enum Delivery {
    #[default]
    Waiting,
    Ready(Arc<()>),
    Failed(String),
    Closed,
}

#[derive(Default)]
pub struct Readiness(watch::Sender<Delivery>);

impl Readiness {
    /// Publish a startup state. `Closed` is final, and `Ready` is taken only
    /// while `Waiting` (a failure stays until the next `Waiting`).
    pub fn publish(&self, value: Delivery) {
        self.0.send_if_modified(|current| {
            if matches!(current, Delivery::Closed)
                || matches!(&value, Delivery::Ready(_)) && !matches!(current, Delivery::Waiting)
            {
                return false;
            }
            *current = value;
            true
        });
    }

    /// Wait for a settled state: the ready Host generation, or why not.
    pub async fn wait(&self) -> Result<Arc<()>, String> {
        let mut state = self.0.subscribe();
        let settled = state
            .wait_for(|v| !matches!(v, Delivery::Waiting))
            .await
            .expect("the startup owner retains its sender");
        match &*settled {
            Delivery::Ready(instance) => Ok(instance.clone()),
            Delivery::Failed(message) => Err(message.clone()),
            Delivery::Closed => Err("Desktop Host is unavailable".into()),
            Delivery::Waiting => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn document_waits_for_workspace_selection_and_cannot_reopen_a_closed_boot() {
        let ready = Readiness::default();
        let instance = Arc::new(());
        let reader = ready.wait();
        tokio::pin!(reader);
        tokio::select! {
            biased;
            _ = &mut reader => panic!("document was released before the workspace was selected"),
            _ = std::future::ready(()) => {}
        }
        ready.publish(Delivery::Ready(instance.clone()));
        assert!(Arc::ptr_eq(&reader.await.unwrap(), &instance));
        ready.publish(Delivery::Waiting);
        ready.publish(Delivery::Failed("startup failed".into()));
        assert_eq!(ready.wait().await.unwrap_err(), "startup failed");
        ready.publish(Delivery::Ready(instance.clone()));
        assert_eq!(ready.wait().await.unwrap_err(), "startup failed");
        ready.publish(Delivery::Closed);
        ready.publish(Delivery::Ready(instance));
        assert_eq!(
            ready.wait().await.unwrap_err(),
            "Desktop Host is unavailable"
        );
    }
}
