//! The sole packaged owner Peer. Shell navigation disposes its subscriptions.
use crate::{backend, native_documents};
use ported_runtime::{host_stream::HostStreams, workspaces::WorkspaceFile};
use tauri::Webview;
use uuid::Uuid;

#[tauri::command]
pub(crate) async fn host_stream_open(
    webview: Webview,
    endpoint: String,
    payload: String,
) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    let host = backend::access(&webview)?;
    let streams = host.streams.clone();
    let generation = streams.generation();
    if endpoint == HostStreams::ACCOUNT_WATCH {
        let owner = host.welcome.as_ref().ok().cloned();
        return host.blocking(move || streams.open_account(generation, &payload, owner.as_deref()))
            .await
            .map_err(|error| error.to_string())?
            .map(|id| id.to_string());
    }
    let feed = match (&host.workspace_services, &host.workspace_file) {
        (Ok(()), Ok(WorkspaceFile::Observed(feed))) => Some(feed.clone()),
        _ => None,
    };
    host.blocking(move || streams.open(generation, &endpoint, &payload, feed))
        .await
        .map_err(|e| e.to_string())?
        .map(|id| id.to_string())
}

#[tauri::command]
pub(crate) async fn host_stream_next(
    webview: Webview,
    stream_id: String,
) -> Result<Option<String>, String> {
    native_documents::trusted(&webview)?;
    let id = Uuid::parse_str(&stream_id).map_err(|_| "Invalid Host stream ID")?;
    // An idle pull must not hold a backend admission during Host shutdown.
    let streams = backend::access(&webview)?.streams.clone();
    streams.next(id).await
}

#[tauri::command]
pub(crate) async fn host_stream_close(webview: Webview, stream_id: String) -> Result<(), String> {
    native_documents::trusted(&webview)?;
    let id = Uuid::parse_str(&stream_id).map_err(|_| "Invalid Host stream ID")?;
    let host = backend::access(&webview)?;
    let streams = host.streams.clone();
    host.blocking(move || streams.close(id))
        .await
        .map_err(|e| e.to_string())?
}
