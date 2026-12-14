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
    host.run(move |host| {
        let streams = &*host.streams;
        let generation = streams.generation();
        if endpoint == HostStreams::ACCOUNT_WATCH {
            let owner = host.welcome.as_ref().ok().cloned();
            return streams.open_account(generation, &payload, owner.as_deref());
        }
        let feed = match (&host.workspace_services, &*host.workspace_file) {
            (Ok(()), Ok(WorkspaceFile::Observed(feed))) => Some(feed.clone()),
            _ => None,
        };
        streams.open(generation, &endpoint, &payload, feed)
    })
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
    let host = backend::access(&webview)?.detach();
    host.spawn(move |host| async move { host.streams.next(id).await })
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn host_stream_close(webview: Webview, stream_id: String) -> Result<(), String> {
    native_documents::trusted(&webview)?;
    let id = Uuid::parse_str(&stream_id).map_err(|_| "Invalid Host stream ID")?;
    let host = backend::access(&webview)?;
    host.run(move |host| host.streams.close(id))
        .await
        .map_err(|e| e.to_string())?
}
