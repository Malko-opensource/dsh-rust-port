// Generated from the released V4 system-message field validator.
use crate::error_classes::{NativeError, port_error_2b1f39772361::SessionFormatError};
use crate::session_format_json::{count, is_object};
use crate::wire::WireText;
use crate::wire_json::JsonRef;
fn failure(message: &str) -> NativeError { SessionFormatError(Some(&WireText::from(message)), None) }
fn record<'a>(value: Option<JsonRef<'a>>, subject: &str) -> Result<Option<JsonRef<'a>>, NativeError> {
    if value.is_some_and(is_object) { Ok(value) } else { Err(failure(&format!("format v4 {} requires an object", subject))) }
}
fn string(value: Option<JsonRef<'_>>, subject: &str, nonempty: bool) -> Result<(), NativeError> {
    if value.and_then(JsonRef::text).is_some_and(|s| !nonempty || !s.0.is_empty()) { return Ok(()); }
    Err(failure(&format!("format v4 {} requires a string{}", subject, if nonempty { " with content" } else { "" })))
}
fn positive(value: Option<JsonRef<'_>>, subject: &str) -> Result<(), NativeError> {
    if count(value, &WireText::from(subject).0)? == 0 { return Err(failure(&format!("format v4 {} must be positive", subject))); }
    Ok(())
}
fn equal(value: Option<JsonRef<'_>>, expected: &str) -> bool { value.and_then(JsonRef::text).is_some_and(|v| v.0.iter().copied().eq(expected.encode_utf16())) }
fn image(value: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    let v_attachment = record(value, "system image attachment")?;
    string(v_attachment.and_then(|r| r.member("attachmentId")), "system image attachmentId", true)?;
    if !(["image/png", "image/jpeg", "image/webp", "image/gif"].iter().any(|label| equal(v_attachment.and_then(|r| r.member("mediaType")), label))) {
        return Err(failure("format v4 system image requires a supported mediaType"));
    }
    count(v_attachment.and_then(|r| r.member("bytes")), &WireText::from("system image bytes").0)?;
    positive(v_attachment.and_then(|r| r.member("width")), "system image width")?;
    positive(v_attachment.and_then(|r| r.member("height")), "system image height")?;
    if v_attachment.and_then(|r| r.member("name")).is_some() {
        string(v_attachment.and_then(|r| r.member("name")), "system image name", false)?;
    }
    if v_attachment.and_then(|r| r.member("originalDimensions")).is_some() {
        let v_original = record(v_attachment.and_then(|r| r.member("originalDimensions")), "system image originalDimensions")?;
        positive(v_original.and_then(|r| r.member("width")), "system image original width")?;
        positive(v_original.and_then(|r| r.member("height")), "system image original height")?;
    }
    Ok(())
}
pub fn assert_system_message_fields(row: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    if !row.is_some_and(is_object) || !equal(row.and_then(|r| r.member("type")), "system/message") { return Ok(()); }
    check_data(row.and_then(|r| r.member("data")))
}
fn check_data(data: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    let v_data = record(data, "system/message data")?;
    positive(v_data.and_then(|r| r.member("turn")), "system/message turn")?;
    positive(v_data.and_then(|r| r.member("step")), "system/message step")?;
    let v_message = record(v_data.and_then(|r| r.member("message")), "system message")?;
    string(v_message.and_then(|r| r.member("id")), "system message id", true)?;
    if !equal(v_message.and_then(|r| r.member("role")), "system") {
        return Err(failure("format v4 system message requires system role"));
    }
    let v_content = v_message.and_then(|r| r.member("content"));
    if !(v_content.and_then(JsonRef::items).is_some()) {
        return Err(failure("format v4 system message requires content array"));
    }
    for item in v_content.and_then(JsonRef::items).expect("checked array") {
        let v_block = record(Some(item), "system content block")?;
        string(v_block.and_then(|r| r.member("type")), "system content type", true)?;
        let tag = v_block.and_then(|r| r.member("type"));
        if equal(tag, "text") || equal(tag, "reasoning") {
            string(v_block.and_then(|r| r.member("text")), "system content text", false)?;
        }
        else if equal(tag, "tool-call") {
            string(v_block.and_then(|r| r.member("id")), "system tool-call id", true)?;
            string(v_block.and_then(|r| r.member("name")), "system tool-call name", true)?;
            string(v_block.and_then(|r| r.member("arguments")), "system tool-call arguments", false)?;
        }
        else if equal(tag, "image") {
            image(v_block.and_then(|r| r.member("attachment")))?;
        }
        else if equal(tag, "tool-result") {
            return Err(failure("format v4 system content rejects retired tool-result wrappers"));
        }
    }
    Ok(())
}
