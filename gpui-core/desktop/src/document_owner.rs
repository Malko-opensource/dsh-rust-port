//! Binds an invoke to the primary document that sent it. Electron compares the
//! sender frame (`main.ts` assertMainApplication / assertProductSender). Tauri
//! only reports the webview, whose current document may already be a successor
//! of the caller, so each call names its document id and the shell re-reads
//! the id from the live top document before and after native work.
use std::time::Duration;
use tauri::{Manager, Webview};
use tokio::sync::watch;

pub(crate) const REJECTED: &str = "dsh desktop: rejected IPC from an unowned renderer";

/// Generation of the primary document; bumped when a navigation starts and
/// when the window is destroyed, so pending work can cancel immediately.
pub(crate) struct Lifetime(watch::Sender<u64>);

impl Default for Lifetime {
    fn default() -> Self {
        Self(watch::channel(0).0)
    }
}

impl Lifetime {
    fn bump(&self) {
        self.0
            .send_modify(|generation| *generation = generation.wrapping_add(1));
    }
}

pub(crate) fn invalidate(owner: &impl Manager<tauri::Wry>) {
    if let Some(lifetime) = owner.try_state::<Lifetime>() {
        lifetime.bump();
    }
}

#[cfg(test)]
pub(crate) fn navigate(lifetime: &Lifetime) {
    lifetime.bump();
}

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

async fn current_id(webview: &Webview) -> Option<String> {
    let (send, received) = tokio::sync::oneshot::channel();
    let send = std::sync::Mutex::new(Some(send));
    webview
        .eval_with_callback("window.__DSH_BOOT_DOCUMENT_ID__", move |json| {
            if let Some(send) = send.lock().unwrap().take() {
                let _ = send.send(json);
            }
        })
        .ok()?;
    let json = tokio::time::timeout(Duration::from_secs(5), received)
        .await
        .ok()?
        .ok()?;
    serde_json::from_str::<String>(&json).ok()
}

/// Whether a bound document is still current, usable off the async runtime.
pub(crate) struct Liveness {
    generation: u64,
    changes: watch::Receiver<u64>,
}

impl Liveness {
    pub(crate) fn live(&self) -> bool {
        *self.changes.borrow() == self.generation
    }
}

/// One invoking document and its cancellation signal.
pub(crate) struct Document {
    generation: u64,
    changes: watch::Receiver<u64>,
    id: String,
}

impl Document {
    fn new(lifetime: &Lifetime, id: &str) -> Self {
        let changes = lifetime.0.subscribe();
        let generation = *changes.borrow();
        Self {
            generation,
            changes,
            id: id.to_owned(),
        }
    }

    /// Accept only the current primary document carrying `id`.
    pub(crate) async fn bind(webview: &Webview, id: &str) -> Result<Self, String> {
        if !crate::shell_window::primary_document(webview) || !valid_id(id) {
            return Err(REJECTED.into());
        }
        let document = Self::new(&webview.state::<Lifetime>(), id);
        document.confirm(webview).await?;
        Ok(document)
    }

    /// A binding without a webview, for tests of cancellation consumers.
    #[cfg(test)]
    pub(crate) fn unbound(lifetime: &Lifetime) -> Self {
        Self::new(lifetime, "0123456789abcdef0123456789abcdef")
    }

    /// No navigation or close happened since binding.
    pub(crate) fn live(&self) -> bool {
        *self.changes.borrow() == self.generation
    }

    /// A `live` check that blocking work can carry.
    pub(crate) fn liveness(&self) -> Liveness {
        Liveness {
            generation: self.generation,
            changes: self.changes.clone(),
        }
    }

    /// Re-read the live top document; a successor never inherits the call.
    pub(crate) async fn confirm(&self, webview: &Webview) -> Result<(), String> {
        let read = current_id(webview).await;
        if self.live()
            && crate::shell_window::primary_document(webview)
            && read.as_deref() == Some(&self.id)
        {
            Ok(())
        } else {
            Err(REJECTED.into())
        }
    }

    /// Resolves once the document navigated away or its window closed.
    pub(crate) async fn closed(&self) {
        self.closed_owned().await
    }

    /// `closed` without borrowing the binding, for watcher tasks.
    pub(crate) fn closed_owned(&self) -> impl std::future::Future<Output = ()> + Send + 'static {
        let mut changes = self.changes.clone();
        let generation = self.generation;
        async move {
            let _ = changes.wait_for(|value| *value != generation).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_the_boot_document_hex_form() {
        assert!(valid_id("0123456789abcdef0123456789ABCDEF"));
        for bad in [
            "",
            "xyz",
            "0123456789abcdef0123456789abcde",
            "0123456789abcdef0123456789abcdeg",
        ] {
            assert!(!valid_id(bad));
        }
    }

    #[test]
    fn navigation_cancels_bound_documents_and_later_binds_see_the_new_generation() {
        tauri::async_runtime::block_on(async {
            let lifetime = Lifetime::default();
            let first = Document::new(&lifetime, "a");
            assert!(first.live());
            navigate(&lifetime);
            assert!(!first.live());
            tokio::time::timeout(Duration::from_secs(1), first.closed())
                .await
                .expect("cancelled");
            let second = Document::new(&lifetime, "b");
            assert!(second.live());
            assert!(
                tokio::time::timeout(Duration::from_millis(20), second.closed())
                    .await
                    .is_err()
            );
        });
    }
}
