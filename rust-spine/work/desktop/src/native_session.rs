//! Tauri commands for owner Sessions and the unary gateways. The bodies are
//! `desktop_core::native_session`; each command first checks that its
//! caller is the trusted workspace document, then passes the Host accessor.
use crate::{backend, native_documents};
use desktop_core::native_session as core;
use tauri::Webview;

#[tauri::command]
pub(crate) async fn session_fork(webview: Webview, request: String) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_fork(|| backend::access(&webview), request).await
}

#[tauri::command]
pub(crate) async fn session_prompt(webview: Webview, request: String) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_prompt(|| backend::access(&webview), request).await
}

#[tauri::command]
pub(crate) async fn session_file_upload(
    webview: Webview,
    session_id: String,
    request: String,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_file_upload(|| backend::access(&webview), session_id, request).await
}

#[tauri::command]
pub(crate) async fn session_cancel(webview: Webview, request: String) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_cancel(|| backend::access(&webview), request).await
}

#[tauri::command]
pub(crate) async fn session_update_queue(
    webview: Webview,
    request: String,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_update_queue(|| backend::access(&webview), request).await
}

#[tauri::command]
pub(crate) async fn session_create(webview: Webview, request: String) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_create(|| backend::access(&webview), request).await
}

#[tauri::command]
pub(crate) async fn session_model_catalog(webview: Webview) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_model_catalog(|| backend::access(&webview)).await
}

#[tauri::command]
pub(crate) async fn session_select_model(
    webview: Webview,
    request: String,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_select_model(|| backend::access(&webview), request).await
}

/// Unary `session/*` endpoints served by the native Session host
/// (`ported_runtime::plugins::session_host`). The packet is `{ok:true,value}`
/// JSON; a failure is Remote failure JSON. `requestId` names the call for
/// [`session_host_cancel`] (the renderer's `AbortSignal`).
#[tauri::command]
pub(crate) async fn session_host_request(
    webview: Webview,
    endpoint: String,
    request: String,
    request_id: Option<String>,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::session_host_request(|| backend::access(&webview), endpoint, request, request_id).await
}

/// Unary Remote methods only a plugin of the desktop root serves (e.g.
/// `agentTeams/setEnabled`), dispatched through
/// `ported_runtime::plugin_host::gateway`. `request` is the wire `args`
/// object; the packet is `{ok:true,value}` JSON, a failure Remote failure JSON.
#[tauri::command]
pub(crate) async fn plugin_remote_request(webview: Webview, endpoint: String, request: String) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::plugin_remote_request(|| backend::access(&webview), endpoint, request).await
}

/// Cancel one in-flight [`session_host_request`] by its `requestId`.
#[tauri::command]
pub(crate) async fn session_host_cancel(webview: Webview, request_id: String) -> Result<(), String> {
    native_documents::trusted(&webview)?;
    core::session_host_cancel(move || backend::access(&webview), request_id).await
}
