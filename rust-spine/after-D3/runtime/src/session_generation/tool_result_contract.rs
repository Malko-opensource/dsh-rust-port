// Generated from V4 tool-role.ts and fork-result.ts.
pub fn assert_tool_result_message(event: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    if event.is_none_or(|v| v.kind() == JsonKind::Null) { return Err(null_event(event.is_some())); }
    if !(equal(event.and_then(|v| v.member("type")), "tool/result")) { return Ok(()); }
    let mut subject = WireText::from("format v4 tool/result at seq ");
    append_js_text(&mut subject.0, event.and_then(|r| r.member("seq")))?;
    let data = event.and_then(|v| v.member("data"));
    if !(data.is_some_and(is_object)) { return Err(field_failure(&subject, " data must be an object")); }
    let message = data.and_then(|v| v.member("message"));
    if !(message.is_some_and(is_object)) { return Err(field_failure(&subject, " message must be an object")); }
    let id = message.and_then(|v| v.member("id"));
    let role = message.and_then(|v| v.member("role"));
    let tool_call_id = message.and_then(|v| v.member("toolCallId"));
    let source = message.and_then(|v| v.member("source"));
    let is_error = message.and_then(|v| v.member("isError"));
    let content = message.and_then(|v| v.member("content"));
    let source_call_id = source.and_then(|s| s.member("callId"));
    if !(id.and_then(JsonRef::text).is_some()) || id.and_then(JsonRef::text).is_some_and(|s| s.0.is_empty()) { return Err(field_failure(&subject, " requires a first-class message with a string id")); }
    if !(equal(role, "tool")) { return Err(field_failure(&subject, " requires a tool-role message")); }
    if (!(tool_call_id.and_then(JsonRef::text).is_some()) || tool_call_id.and_then(JsonRef::text).is_some_and(|s| s.0.is_empty())) || !(source_call_id.and_then(JsonRef::text) == tool_call_id.and_then(JsonRef::text)) { return Err(field_failure(&subject, " requires toolCallId matching its tool source")); }
    if !(source.is_some_and(is_object)) || !(equal(source.and_then(|v| v.member("kind")), "tool")) { return Err(field_failure(&subject, " requires a tool source")); }
    if !(content.and_then(JsonRef::items).is_some()) { return Err(field_failure(&subject, " requires array content")); }
    if content.and_then(JsonRef::items).is_some_and(|mut items| items.any(|item| { let block = Some(item); block.is_some_and(is_object) && equal(block.and_then(|v| v.member("type")), "tool-result") })) { return Err(field_failure(&subject, " content must not contain a released tool-result wrapper")); }
    if !(is_error.is_none()) && !(is_error.and_then(JsonRef::boolean).is_some()) { return Err(field_failure(&subject, " isError must be boolean when present")); }
    if !(data.and_then(|v| v.member("error")).is_none()) && !(is_error.and_then(JsonRef::boolean) == Some(true)) { return Err(field_failure(&subject, " carries error metadata for a non-error tool result")); }
    Ok(())
}
const FORK_ERROR: &str = "invalid V4 not-started fork result";
