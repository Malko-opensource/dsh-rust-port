// Generated from the pinned stream validators.
pub const REMOTE_STREAM_MUX_PATH: &str = "/api/remote.mux";
pub const REMOTE_EVENT_STREAM_ENDPOINT: &str = "$events";
pub const REMOTE_EVENT_RESULT_ENDPOINT: &str = "$events/result";
pub(super) const INVALID_JSON: &str = "api gateway: Remote stream message is not JSON";
pub(super) const NON_OBJECT: &str = "api gateway: Remote stream message must be an object";
fn client_frame(root: JsonRef<'_>) -> Result<(), &'static str> {
    if (text_equals(root.member("type"), "cancel") || text_equals(root.member("type"), "end"))
        && exact_keys(Some(root), &["type", "streamId"])
        && nonempty_text(root.member("streamId")) {
        return Ok(());
    }
    if text_equals(root.member("type"), "item")
        && (exact_keys(Some(root), &["type", "streamId"]) || exact_keys(Some(root), &["type", "streamId", "value"]))
        && nonempty_text(root.member("streamId"))
        && (!(Some(root).and_then(|v| v.member("value")).is_some()) || lossless(root.member("value"))) {
        return Ok(());
    }
    if text_equals(root.member("type"), "open")
        && exact_keys(Some(root), &["type", "streamId", "endpoint", "payload"])
        && nonempty_text(root.member("streamId"))
        && is_text(root.member("endpoint"))
        && nonempty_text(root.member("endpoint")) {
        return Ok(());
    }
    Err("api gateway: invalid Remote stream client message")
}
fn server_frame(root: JsonRef<'_>) -> Result<(), &'static str> {
    if text_equals(root.member("type"), "item")
        && (exact_keys(Some(root), &["type", "streamId"]) || exact_keys(Some(root), &["type", "streamId", "value"]))
        && nonempty_text(root.member("streamId")) {
        return Ok(());
    }
    if text_equals(root.member("type"), "end")
        && exact_keys(Some(root), &["type", "streamId"])
        && nonempty_text(root.member("streamId")) {
        return Ok(());
    }
    if text_equals(root.member("type"), "error")
        && exact_keys(Some(root), &["type", "streamId", "error"])
        && nonempty_text(root.member("streamId"))
        && is_object(root.member("error"))
        && exact_keys(root.member("error"), &["code", "message", "details"])
        && is_text(root.member("error").and_then(|v| v.member("code")))
        && is_text(root.member("error").and_then(|v| v.member("message")))
        && is_object(root.member("error").and_then(|v| v.member("details"))) {
        return Ok(());
    }
    Err("api gateway: invalid Remote stream server message")
}
