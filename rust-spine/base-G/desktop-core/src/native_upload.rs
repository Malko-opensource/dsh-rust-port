//! Pull-based raw uploads: a shell opens a transfer, pushes bounded chunks
//! and ends (or cancels) it; the bytes stream into the attachment store of
//! the Session's Agent. The Tauri shell feeds it from raw IPC bodies.
use crate::{
    backend::HostUse,
    native_session::{failure, upload_agent},
};
use ported_runtime::{
    atomic_write::AbortSignal,
    attachment_store::{Chunks, Result as StoreResult},
    read_image::MediaType,
    wire::WireText,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

/// The largest chunk one push may carry.
pub const CHUNK_BYTES: usize = 256 * 1024;
type UploadResult = Result<String, String>;

struct Receiver(mpsc::Receiver<Vec<u8>>);
impl Chunks for Receiver {
    type Item = Vec<u8>;

    async fn next(&mut self) -> StoreResult<Option<Self::Item>> {
        Ok(self.0.recv().await)
    }
}

struct Transfer {
    sender: Mutex<Option<mpsc::Sender<Vec<u8>>>>,
    result: Mutex<Option<oneshot::Receiver<UploadResult>>>,
    signal: AbortSignal,
}

impl Transfer {
    fn end(&self) {
        self.sender.lock().unwrap().take();
    }

    fn cancel(&self) {
        self.signal.abort("File upload cancelled".into());
        self.end();
    }
}

pub struct Uploads(Mutex<Option<HashMap<Uuid, Arc<Transfer>>>>);
impl Uploads {
    pub fn open() -> Self {
        Self(Mutex::new(Some(HashMap::new())))
    }

    pub fn close(&self) {
        if let Some(active) = self.0.lock().unwrap().take() {
            for transfer in active.into_values() {
                transfer.cancel();
            }
        }
    }

    fn insert(&self, id: Uuid, transfer: Arc<Transfer>) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .as_mut()
            .ok_or_else(|| {
                failure(
                    "gateway/service-unavailable",
                    "File uploads are closing",
                    json!({}),
                )
            })?
            .insert(id, transfer);
        Ok(())
    }

    fn get(&self, id: &Uuid) -> Option<Arc<Transfer>> {
        self.0.lock().unwrap().as_ref()?.get(id).cloned()
    }

    fn remove(&self, id: &Uuid) {
        if let Some(active) = self.0.lock().unwrap().as_mut() {
            active.remove(id);
        }
    }
}

fn invalid(message: &str) -> String {
    failure("gateway/input-invalid", message, json!({}))
}

fn id(value: &str) -> Result<Uuid, String> {
    Uuid::parse_str(value).map_err(|_| invalid("Invalid file upload id"))
}

/// Open a transfer for `request` (`{sessionId, name?, mediaType?}`) and
/// return its id. `access` is called after the request validated.
pub async fn file_upload_begin(
    access: impl FnOnce() -> Result<HostUse, String>,
    request: String,
) -> Result<String, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Begin {
        session_id: WireText,
        name: Option<WireText>,
        media_type: Option<WireText>,
    }

    let request: Begin =
        serde_json::from_str(&request).map_err(|error| invalid(&error.to_string()))?;
    let media_type = request
        .media_type
        .map(|media_type| {
            let value = String::from_utf16_lossy(&media_type.0);
            MediaType::from_wire_value(&value).ok_or_else(|| {
                failure(
                    "session/attachment-invalid",
                    "Image type is not accepted by this deployment.",
                    json!({"reason":"UNSUPPORTED_IMAGE_TYPE"}),
                )
            })
        })
        .transpose()?;
    let host = access()?;
    let attachments = host
        .attachments
        .as_ref()
        .map_err(|error| failure("gateway/service-unavailable", error, json!({})))?
        .clone();
    // Resolving the Agent touches the Agent registries and Session store:
    // on the host thread.
    let session_id = request.session_id.clone();
    let agent = host
        .spawn(move |host| async move { upload_agent(&host, &session_id).await })
        .await
        .map_err(|error| failure("gateway/internal", &error.to_string(), json!({})))??;
    let (sender, receiver) = mpsc::channel(1);
    let (finished, result) = oneshot::channel();
    let signal = AbortSignal::default();
    let transfer = Arc::new(Transfer {
        sender: Mutex::new(Some(sender)),
        result: Mutex::new(Some(result)),
        signal: signal.clone(),
    });
    let id = Uuid::new_v4();
    host.uploads.insert(id, transfer)?;
    let runtime = host.runtime().clone();
    runtime.spawn(async move {
        let _admission = host;
        let result = match agent {
            crate::native_session::UploadOwner::Live(agent) => {
                agent
                    .upload_owner_stream(&attachments, &mut Receiver(receiver), request.name, media_type, &signal)
                    .await
            }
            crate::native_session::UploadOwner::Spine(sessions, agent) => {
                use ported_runtime::desktop_sessions::DesktopSessions;
                match DesktopSessions::admit_stream(&attachments, &mut Receiver(receiver), request.name, media_type, &signal).await {
                    Ok(_) if signal.reason().is_some() => Err(ported_runtime::live_agents::PromptFailure::new(
                        "session/agent-busy",
                        "File upload cancelled",
                        Some("File upload cancelled".into()),
                    )),
                    // Staging touches the Agent registry: on the host thread.
                    Ok(staged) => match _admission.spawn(move |_| async move { sessions.stage_upload(&agent, staged).await }).await {
                        Ok(staged) => staged,
                        Err(error) => Err(ported_runtime::live_agents::PromptFailure::new(
                            "gateway/internal",
                            error.to_string(),
                            None,
                        )),
                    },
                    Err(error) => Err(error),
                }
            }
        }
            .map(|value| json!({"ok":true,"value":value}).to_string())
            .map_err(|error| {
                failure(
                    error.code,
                    &error.message,
                    error
                        .reason
                        .map_or_else(|| json!({}), |reason| json!({"reason":reason})),
                )
            });
        let _ = finished.send(result);
    });
    Ok(id.to_string())
}

/// Push one chunk into the transfer named by `raw_id` (the shell's
/// `x-dsh-upload-id`; `None` when the caller sent none). `bytes` is `None`
/// when the body was not raw bytes. `Ok(false)`: the transfer stopped reading.
pub async fn file_upload_chunk(
    access: impl FnOnce() -> Result<HostUse, String>,
    raw_id: Option<&str>,
    bytes: Option<&[u8]>,
) -> Result<bool, String> {
    let raw_id = raw_id.ok_or_else(|| invalid("Missing file upload id"))?;
    let id = id(raw_id)?;
    let Some(bytes) = bytes else {
        return Err(invalid("Expected raw file upload bytes"));
    };
    if bytes.is_empty() || bytes.len() > CHUNK_BYTES {
        return Err(invalid("File upload chunk has an invalid length"));
    }
    let host = access()?;
    let transfer = host
        .uploads
        .get(&id)
        .ok_or_else(|| invalid("File upload is no longer active"))?;
    let sender = transfer
        .sender
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| invalid("File upload has already ended"))?;
    Ok(sender.send(bytes.to_vec()).await.is_ok())
}

/// End a transfer and wait for its stored value (the `{ok, value}` packet),
/// or cancel it (`Ok(None)`).
pub async fn file_upload_end(
    access: impl FnOnce() -> Result<HostUse, String>,
    upload_id: String,
    cancel: bool,
) -> Result<Option<String>, String> {
    let id = id(&upload_id)?;
    let host = access()?;
    let Some(transfer) = host.uploads.get(&id) else {
        return if cancel {
            Ok(None)
        } else {
            Err(invalid("File upload is no longer active"))
        };
    };
    if cancel {
        transfer.cancel();
        host.uploads.remove(&id);
        return Ok(None);
    }
    transfer.end();
    let result = transfer
        .result
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| invalid("File upload has already ended"))?;
    let outcome = result.await;
    host.uploads.remove(&id);
    outcome
        .map_err(|_| failure("gateway/internal", "File upload worker stopped", json!({})))?
        .map(Some)
}
