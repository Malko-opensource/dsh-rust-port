//! Host error payload on the original Remote carrier. JS ErrorOptions.cause is process-local.
use crate::error_classes::{
    port_error_713e480fd4f9 as attachment_errors, port_index_ba7e112955e4 as workspace_errors,
};
use crate::remote_details::*;
use crate::wire::{MaybeMissing, WireText};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct RemoteFailure {
    pub message: WireText,
    #[serde(flatten)]
    pub failure: RemoteDetails,
}

impl From<&str> for WireText {
    fn from(value: &str) -> Self {
        Self(value.encode_utf16().collect())
    }
}

fn surrounded(prefix: &str, units: &[u16], suffix: &str) -> WireText {
    WireText(
        prefix
            .encode_utf16()
            .chain(units.iter().copied())
            .chain(suffix.encode_utf16())
            .collect(),
    )
}

impl RemoteFailure {
    pub fn internal(message: &str) -> Self {
        Self {
            message: message.into(),
            failure: RemoteDetails::gateway_internal(D_gateway_internal {}),
        }
    }
    pub fn bad_request(message: &str) -> Self {
        Self {
            message: message.into(),
            failure: RemoteDetails::gateway_bad_request(D_gateway_bad_request {
                f_issues: MaybeMissing::Missing,
            }),
        }
    }
    pub fn workspace_not_found(id: &[u16]) -> Self {
        Self {
            message: surrounded("Workspace \"", id, "\" not found"),
            failure: RemoteDetails::workspace_not_found(D_workspace_not_found {
                f_workspaceId: WireText(id.to_vec()),
            }),
        }
    }
    pub fn archived_pin(id: &WireText) -> Self {
        Self {
            message: workspace_errors::WorkspaceArchivedSessionPinError(id).message,
            failure: RemoteDetails::gateway_bad_request(D_gateway_bad_request {
                f_issues: MaybeMissing::Missing,
            }),
        }
    }
    pub fn unknown_pin(id: &WireText) -> Self {
        Self {
            message: workspace_errors::WorkspaceUnknownSessionError(id, &WireText::from("pin"))
                .message,
            failure: RemoteDetails::session_not_found(D_session_not_found {
                f_sessionId: id.clone(),
            }),
        }
    }
    pub fn name_conflict(title: &[u16]) -> Self {
        Self {
            message: surrounded("Workspace name '", title, "' is already in use"),
            failure: RemoteDetails::workspace_name_conflict(D_workspace_name_conflict {
                f_name: WireText(title.to_vec()),
            }),
        }
    }
    pub fn invalid_session_move(
        workspace: &WireText,
        path: &[u16],
        id: &WireText,
        before: Option<&WireText>,
        missing_source: bool,
    ) -> Self {
        let mut message = "cannot move session '".encode_utf16().collect::<Vec<_>>();
        message.extend_from_slice(&id.0);
        if let Some(anchor) = before.filter(|_| !missing_source) {
            message.extend("' before '".encode_utf16());
            message.extend_from_slice(&anchor.0);
        }
        message.extend("' in workspace '".encode_utf16());
        message.extend_from_slice(path);
        message.extend(
            if missing_source {
                "': the session is not accounted"
            } else {
                "': the anchor session is not accounted"
            }
            .encode_utf16(),
        );
        Self {
            message: WireText(message),
            failure: RemoteDetails::workspace_move_invalid(D_workspace_move_invalid {
                f_workspaceId: workspace.clone(),
                f_sessionId: id.clone(),
                f_beforeSessionId: before
                    .cloned()
                    .map_or(MaybeMissing::Missing, MaybeMissing::Present),
            }),
        }
    }
    pub fn invalid_path(path: &[u16], cause: &str) -> Self {
        Self {
            message: surrounded(
                "cannot create a Workspace at \"",
                path,
                &format!("\": {cause}"),
            ),
            failure: RemoteDetails::workspace_invalid_path(D_workspace_invalid_path {
                f_path: WireText(path.to_vec()),
            }),
        }
    }
    pub fn attachment(error: crate::image_store::AttachmentError) -> Self {
        let native = attachment_errors::AttachmentError(
            &WireText::from(error.message),
            &WireText::from(error.code.as_str()),
            None,
        );
        let reason = native.field("code").expect("AttachmentError.code").clone();
        Self {
            message: native.message,
            failure: RemoteDetails::session_attachment_invalid(D_session_attachment_invalid {
                f_reason: reason,
            }),
        }
    }

    /// Send JSON text across Tauri because its intermediate JSON value cannot hold unpaired surrogates.
    pub fn into_ipc(self) -> String {
        serde_json::to_string(&self).expect("native failure contains only valid wire values")
    }
}

impl From<String> for RemoteFailure {
    fn from(message: String) -> Self {
        Self::internal(&message)
    }
}

/// Keep extensible error details intact when forwarding across a carrier. A
/// consumer may request a typed view without dropping fields added by a plugin.
#[derive(serde::Deserialize, Serialize, Debug)]
pub struct RemotePacket {
    pub code: WireText,
    pub message: WireText,
    pub details: Box<serde_json::value::RawValue>,
}

impl RemotePacket {
    pub fn known_details(&self) -> serde_json::Result<Option<RemoteDetails>> {
        match String::from_utf16(&self.code.0) {
            Ok(code) => RemoteDetails::decode(&code, &self.details),
            Err(_) => Ok(None),
        }
    }
}
