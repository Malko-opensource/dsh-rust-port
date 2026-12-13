//! The TypeScript wire declarations are generated from the upstream controller.
//! JSON text over the WebView boundary preserves all JS string code units.
use crate::remote_failure::RemoteFailure;
use crate::wire::{LiteralBool, MaybeMissing, SessionId, WireText, WorkspaceId};
use crate::wire_records::port_types_8f628b341b62 as protocol;
use crate::workspaces;
use crate::workspaces::WorkspaceFile;
use serde::{de::DeserializeOwned, Serialize};

fn parse<T: DeserializeOwned>(json: &str) -> Result<T, RemoteFailure> {
    serde_json::from_str(json).map_err(|e| RemoteFailure::bad_request(&e.to_string()))
}
fn encode<T: Serialize>(value: &T) -> Result<String, RemoteFailure> {
    serde_json::to_string(value).map_err(|e| RemoteFailure::internal(&e.to_string()))
}
fn text(value: &str) -> WireText {
    WireText(value.encode_utf16().collect())
}
fn id(value: WorkspaceId) -> Result<String, RemoteFailure> {
    String::from_utf16(&value.value().0)
        .map_err(|_| RemoteFailure::workspace_not_found(&value.value().0))
}
pub(crate) fn view(row: workspaces::View) -> protocol::T_WorkspaceView {
    protocol::T_WorkspaceView {
        f_workspaceId: WorkspaceId::new(text(&row.workspace_id)),
        f_path: WireText(row.path),
        f_title: WireText(row.title),
        f_sessionIds: row
            .session_ids
            .iter()
            .map(|s| SessionId::new(s.clone()))
            .collect(),
        f_createdAt: text(&row.created_at),
        f_updatedAt: text(&row.updated_at),
    }
}

pub fn list(file: &WorkspaceFile) -> Result<String, RemoteFailure> {
    encode(
        &workspaces::list(file)?
            .into_iter()
            .map(view)
            .collect::<Vec<_>>(),
    )
}
pub fn create(file: &WorkspaceFile, request: &str) -> Result<String, RemoteFailure> {
    let input: protocol::T_WorkspaceCreateRequest = parse(request)?;
    let result = workspaces::create(file, &input.f_path.0)
        .map_err(|cause| RemoteFailure::invalid_path(&input.f_path.0, &cause))?;
    encode(&protocol::T_WorkspaceCreateValue {
        f_created: result.created,
        f_workspace: view(result.workspace),
    })
}
pub fn initialize_default(
    file: &WorkspaceFile,
    has_session_service: Result<bool, String>,
    has_sessions: impl FnMut() -> Result<bool, String>,
    resolve_directory: impl FnOnce() -> Result<std::path::PathBuf, String>,
) -> Result<Option<String>, RemoteFailure> {
    workspaces::initialize_default(file, has_session_service, has_sessions, resolve_directory)?
        .map(|workspace| {
            encode(&protocol::T_WorkspaceValue {
                f_workspace: view(workspace),
            })
        })
        .transpose()
}
pub fn rename(file: &WorkspaceFile, request: &str) -> Result<String, RemoteFailure> {
    let input: protocol::T_WorkspaceRenameRequest = parse(request)?;
    let result = workspaces::rename_by_units(file, input.f_workspaceId.value(), &input.f_title.0)?;
    encode(&protocol::T_WorkspaceValue {
        f_workspace: view(result),
    })
}
pub fn remove(file: &WorkspaceFile, request: &str) -> Result<String, RemoteFailure> {
    let input: protocol::T_WorkspaceDeleteRequest = parse(request)?;
    workspaces::unregister(file, &id(input.f_workspaceId)?)?;
    encode(&protocol::T_WorkspaceDeleteValue {
        f_deleted: LiteralBool::<true>,
    })
}
pub fn order(file: &WorkspaceFile, request: &str) -> Result<String, RemoteFailure> {
    let input: protocol::T_WorkspaceInsertBeforeRequest = parse(request)?;
    let before = match &input.f_beforeWorkspaceId {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(key) => Some(key.value()),
    };
    let order = workspaces::order_by_units(file, input.f_workspaceId.value(), before)?;
    encode(&protocol::T_WorkspaceOrderValue {
        f_workspaceIds: order.iter().map(|s| WorkspaceId::new(text(s))).collect(),
    })
}

pub fn set_session_pin(
    file: &WorkspaceFile,
    id: WireText,
    pinned: bool,
    session_known: impl FnOnce(&WireText) -> Result<bool, String>,
) -> Result<String, RemoteFailure> {
    let ids = workspaces::set_session_pin(file, id, pinned, session_known)?;
    encode(&protocol::T_WorkspacePinValue {
        f_pinnedSessionIds: ids.into_iter().map(SessionId::new).collect(),
    })
}

pub fn unarchive_session(file: &WorkspaceFile, request: &str) -> Result<String, RemoteFailure> {
    let input: protocol::T_WorkspaceUnarchiveSessionRequest = parse(request)?;
    let ids = workspaces::unarchive_session(file, input.f_sessionId.value())?;
    encode(&protocol::T_WorkspaceArchiveValue {
        f_archivedSessionIds: ids.into_iter().map(SessionId::new).collect(),
    })
}

pub fn order_session(
    file: &WorkspaceFile,
    store: &dyn crate::session_files::SessionReader,
    request: &str,
) -> Result<String, RemoteFailure> {
    let input: protocol::T_WorkspaceInsertSessionBeforeRequest = parse(request)?;
    let before = match &input.f_beforeSessionId {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(key) => Some(key.value()),
    };
    let result = workspaces::insert_session_before(
        file,
        store,
        input.f_workspaceId.value(),
        input.f_sessionId.value(),
        before,
    )?;
    encode(&protocol::T_WorkspaceValue {
        f_workspace: view(result),
    })
}
