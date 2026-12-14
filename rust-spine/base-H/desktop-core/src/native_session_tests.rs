//! The commands keep the Tauri command's order: requests that fail
//! validation are refused before the Host is admitted, the others admit
//! first. A shell's accessor is called at most once per call.
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

const UNAVAILABLE: &str = "Desktop Host is unavailable";

/// An accessor with no published Host, counting its calls.
fn absent(calls: &AtomicUsize) -> impl Fn() -> Result<HostUse, String> + '_ {
    move || {
        calls.fetch_add(1, Ordering::SeqCst);
        Err(UNAVAILABLE.to_owned())
    }
}

fn code(failure: &str) -> String {
    let value: Value = serde_json::from_str(failure).unwrap_or_else(|_| panic!("not a failure packet: {failure}"));
    value["code"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn invalid_requests_are_refused_before_the_host_is_admitted() {
    let calls = AtomicUsize::new(0);
    let bad = || "{".to_owned();
    let refused = [
        ("session/fork", session_fork(absent(&calls), bad()).await),
        ("session/cancel", session_cancel(absent(&calls), bad()).await),
        ("session/cancel unknown field", session_cancel(absent(&calls), r#"{"sessionId":"s","extra":1}"#.into()).await),
        ("session/updateQueue", session_update_queue(absent(&calls), bad()).await),
        ("session/create", session_create(absent(&calls), bad()).await),
        ("session/selectModel", session_select_model(absent(&calls), bad()).await),
    ];
    for (endpoint, result) in refused {
        assert_eq!(code(&result.unwrap_err()), "gateway/input-invalid", "{endpoint}");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no Host admitted for an invalid request");
}

#[tokio::test]
async fn host_first_commands_report_an_absent_host_once() {
    let calls = AtomicUsize::new(0);
    let results = [
        ("session/prompt", session_prompt(absent(&calls), "{".into()).await),
        ("session/fileUpload", session_file_upload(absent(&calls), "{".into(), "{".into()).await),
        ("session/modelCatalog", session_model_catalog(absent(&calls)).await),
        ("session host", session_host_request(absent(&calls), "session/list".into(), "{}".into(), None).await),
        ("plugin remote", plugin_remote_request(absent(&calls), "agentTeams/setEnabled".into(), "{}".into()).await),
    ];
    let mut admitted = 0;
    for (endpoint, result) in results {
        assert_eq!(result.unwrap_err(), UNAVAILABLE, "{endpoint}");
        admitted += 1;
    }
    assert_eq!(calls.load(Ordering::SeqCst), admitted);
    let cancel_calls = std::sync::Arc::new(AtomicUsize::new(0));
    let counted = cancel_calls.clone();
    let cancelled = session_host_cancel(
        move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Err(UNAVAILABLE.to_owned())
        },
        "request-1".into(),
    )
    .await;
    assert_eq!(cancelled.unwrap_err(), UNAVAILABLE);
    assert_eq!(cancel_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn uploads_validate_ids_and_chunks_before_the_host_is_admitted() {
    use crate::native_upload::{file_upload_begin, file_upload_chunk, file_upload_end, CHUNK_BYTES};
    let calls = AtomicUsize::new(0);
    let message = |failure: String| -> String {
        let value: Value = serde_json::from_str(&failure).unwrap();
        value["message"].as_str().unwrap().to_owned()
    };
    let begin = file_upload_begin(absent(&calls), r#"{"sessionId":"s","extra":true}"#.into()).await;
    assert_eq!(code(&begin.unwrap_err()), "gateway/input-invalid");
    let image = file_upload_begin(absent(&calls), r#"{"sessionId":"s","mediaType":"image/x-unknown"}"#.into()).await;
    assert_eq!(code(&image.unwrap_err()), "session/attachment-invalid");
    let id = "4f1d5a52-8c3e-4d8a-9a4c-0d5cb9a0b8e1";
    let too_long = vec![0u8; CHUNK_BYTES + 1];
    for (raw_id, bytes, expected) in [
        (None, Some(&b"x"[..]), "Missing file upload id"),
        (Some("not-a-uuid"), Some(&b"x"[..]), "Invalid file upload id"),
        (Some(id), None, "Expected raw file upload bytes"),
        (Some(id), Some(&b""[..]), "File upload chunk has an invalid length"),
        (Some(id), Some(too_long.as_slice()), "File upload chunk has an invalid length"),
    ] {
        let refused = file_upload_chunk(absent(&calls), raw_id, bytes).await;
        assert_eq!(message(refused.unwrap_err()), expected);
    }
    let ended = file_upload_end(absent(&calls), "not-a-uuid".into(), true).await;
    assert_eq!(message(ended.unwrap_err()), "Invalid file upload id");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    // Valid input reaches the accessor.
    assert_eq!(file_upload_chunk(absent(&calls), Some(id), Some(b"x")).await.unwrap_err(), UNAVAILABLE);
    assert_eq!(file_upload_end(absent(&calls), id.into(), false).await.unwrap_err(), UNAVAILABLE);
    assert_eq!(file_upload_begin(absent(&calls), r#"{"sessionId":"s"}"#.into()).await.unwrap_err(), UNAVAILABLE);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}
