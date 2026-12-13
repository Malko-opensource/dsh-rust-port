//! Agent-resolving Session commands (`commands.ts` `SessionCommands`,
//! `agent.ts` `ApiSessionAgents.resolveAgent`): `session/rename`.
use super::{
    error::{around, Detail, HostError},
    SessionHost,
};
use crate::{
    live_agents::LiveAgent,
    wire::WireText,
    wire_records::{
        port_index_2e0651680c30::{event_SessionEvent_5bcd9e91c867, T_SessionTitleEventData},
        port_types_3c6919c1ca5e::T_SessionTitleSource,
    },
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RenameRequest {
    pub session_id: WireText,
    pub title: WireText,
}

#[derive(Serialize)]
struct RenameValue {
    title: WireText,
    seq: u64,
}

impl SessionHost {
    /// Resolve or resume one ordinary Session's live Agent.
    pub async fn resolve_agent(&self, id: &WireText) -> Result<Arc<LiveAgent>, HostError> {
        let header = self
            .header(id)
            .map_err(HostError::internal)?
            .ok_or_else(|| HostError::session_not_found(id))?;
        if header.origin.as_deref() == Some("subagent") {
            return Err(HostError {
                code: "session/agent-busy",
                message: around("session \"", id, "\" is owned by subagent routing"),
                details: vec![("reason", Detail::Fixed("use subagent delivery for this child session"))],
            });
        }
        let agents = self
            .agents
            .as_ref()
            .ok_or_else(|| HostError::internal("Agent registry is unavailable"))?;
        agents.activate_owner_session(&header).await.map_err(|error| activation_failure(id, &error))
    }

    /// `session/rename`: append a user-sourced `session/title` after resuming the Session.
    pub async fn rename(&self, request: &RenameRequest) -> Result<String, HostError> {
        let id = &request.session_id;
        self.resolve_agent(id).await?;
        let maximum = self.title_max_bytes.ok_or_else(|| {
            HostError::internal("renaming is unavailable: this deployment mounts no session-title service")
        })?;
        let failed = |error: String| HostError {
            code: "gateway/internal",
            message: around("failed to rename session \"", id, &format!("\": Error: {error}")),
            details: Vec::new(),
        };
        let title = crate::session_title::normalize_title(&request.title, maximum).map_err(failed)?;
        if title.0.is_empty() {
            return Err(HostError::new("session/title-invalid", "session title must contain visible characters")
                .with("sessionId", Detail::Text(id.clone())));
        }
        let writer = self
            .live
            .as_ref()
            .and_then(|live| live.bound(id))
            .ok_or_else(|| failed(format!("session \"{}\" is not live in this store", String::from_utf16_lossy(&id.0))))?;
        let event = event_SessionEvent_5bcd9e91c867(&T_SessionTitleEventData {
            f_title: title.clone(),
            f_messageSeqs: Vec::new(),
            f_source: T_SessionTitleSource::from_user(),
        })
        .map_err(failed)?;
        let records = writer.append(vec![event]).map_err(failed)?;
        #[derive(Deserialize)]
        struct Seq {
            seq: u64,
        }
        let seq = records
            .first()
            .and_then(|record| serde_json::from_str::<Seq>(record.get()).ok())
            .ok_or_else(|| failed("renamed title failed to fold".into()))?
            .seq;
        serde_json::to_string(&RenameValue { title, seq }).map_err(|error| HostError::internal(error.to_string()))
    }
}

/// `ImageAttachmentRef` in schema key order (the gateway's strict parse rebuilds it that way).
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AttachmentRef {
    attachment_id: WireText,
    media_type: MediaType,
    bytes: serde_json::Number,
    width: serde_json::Number,
    height: serde_json::Number,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<WireText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    original_dimensions: Option<Dimensions>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Dimensions {
    width: serde_json::Number,
    height: serde_json::Number,
}
#[derive(Deserialize, Serialize)]
enum MediaType {
    #[serde(rename = "image/png")]
    Png,
    #[serde(rename = "image/jpeg")]
    Jpeg,
    #[serde(rename = "image/webp")]
    Webp,
    #[serde(rename = "image/gif")]
    Gif,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AttachmentRequest {
    /// Gateway permission scope only.
    #[allow(dead_code)]
    session_id: WireText,
    attachment: AttachmentRef,
}

#[derive(Serialize)]
struct AttachmentValue<'a> {
    attachment: &'a AttachmentRef,
    data: String,
}

impl SessionHost {
    /// `session/attachment`: one verified stored image as base64. `Err` is IPC failure text.
    pub fn attachment(&self, request: &AttachmentRequest) -> Result<String, String> {
        read_attachment(self.attachments.as_ref(), request)
    }
}

/// `session/attachment` against the attachment store alone (cold I/O).
pub(crate) fn read_attachment(
    store: Option<&crate::attachment_store::LocalAttachments>,
    request: &AttachmentRequest,
) -> Result<String, String> {
    use base64::Engine;
    let unreadable = || HostError::internal("Unable to read image attachment.").into_ipc();
    let store = store.ok_or_else(unreadable)?;
    let text = serde_json::to_string(&request.attachment).map_err(|_| unreadable())?;
    let reference: crate::image_store::ImageReference = match serde_json::from_str(&text) {
        Ok(reference) => reference,
        // A non-integral size (or a non-UTF-16 id) cannot match any stored image.
        Err(_) => {
            return Err(crate::remote_failure::RemoteFailure::attachment(crate::image_store::AttachmentError {
                code: crate::contracts::port_error_713e480fd4f9::T_AttachmentErrorCode::V_ATTACHMENT_CORRUPT,
                message: "Stored attachment metadata does not match its reference.",
            })
            .into_ipc())
        }
    };
    let data = store
        .read_history_image(&reference)
        .map_err(|error| crate::remote_failure::RemoteFailure::attachment(error).into_ipc())?;
    serde_json::to_string(&AttachmentValue {
        attachment: &request.attachment,
        data: base64::engine::general_purpose::STANDARD.encode(data),
    })
    .map_err(|_| unreadable())
}

/// `resolveAgent`'s failure: another process's write lease is
/// `session/writer-held` with the Session id; anything else is internal.
pub fn activation_failure(id: &WireText, error: &str) -> HostError {
    let held = crate::error_classes::port_errors_9433e41f428d::SessionAlreadyOwnedError(id).message_string();
    if error == held {
        return HostError::new("session/writer-held", error).with("sessionId", Detail::Text(id.clone()));
    }
    HostError {
        code: "gateway/internal",
        message: around("resume failed for session \"", id, &format!("\": Error: {error}")),
        details: Vec::new(),
    }
}
