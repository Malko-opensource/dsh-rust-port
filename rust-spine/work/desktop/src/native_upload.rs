//! Tauri commands for pull-based raw browser uploads over bounded IPC. The
//! transfers are `desktop_core::native_upload`; a chunk arrives as a raw
//! IPC body with its transfer id in the `x-dsh-upload-id` header.
use crate::{backend, native_documents};
use desktop_core::native_upload as core;
use tauri::{
    ipc::{InvokeBody, Request},
    Webview,
};

#[tauri::command]
pub(crate) async fn file_upload_begin(webview: Webview, request: String) -> Result<String, String> {
    native_documents::trusted(&webview)?;
    core::file_upload_begin(|| backend::access(&webview), request).await
}

#[tauri::command]
pub(crate) async fn file_upload_chunk(
    webview: Webview,
    request: Request<'_>,
) -> Result<bool, String> {
    native_documents::trusted(&webview)?;
    let raw_id = request
        .headers()
        .get("x-dsh-upload-id")
        .and_then(|value| value.to_str().ok());
    let bytes = match request.body() {
        InvokeBody::Raw(bytes) => Some(bytes.as_slice()),
        _ => None,
    };
    core::file_upload_chunk(|| backend::access(&webview), raw_id, bytes).await
}

#[tauri::command]
pub(crate) async fn file_upload_end(
    webview: Webview,
    upload_id: String,
    cancel: bool,
) -> Result<Option<String>, String> {
    native_documents::trusted(&webview)?;
    core::file_upload_end(|| backend::access(&webview), upload_id, cancel).await
}
