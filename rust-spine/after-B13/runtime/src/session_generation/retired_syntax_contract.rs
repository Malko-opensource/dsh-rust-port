// Generated from the pinned V4 retired-syntax declarations.
#[allow(unused_parens)]
fn assert_block(v_block: Option<JsonRef<'_>>, v_subject: &WireText) -> Result<(), NativeError> {
    if (v_block.is_some_and(is_object) && text_is(v_block.and_then(|v| v.member("type")), "tool-result")) {
        return Err(SessionFormatError(Some(&{ let mut text = WireText::from(""); text.0.extend_from_slice(&v_subject.0); text.0.extend(" must not contain a released tool-result wrapper".encode_utf16()); text }), None));
    }
    Ok(())
}
#[allow(unused_parens)]
fn assert_content(v_content: Option<JsonRef<'_>>, v_subject: &WireText) -> Result<(), NativeError> {
    if v_content.and_then(JsonRef::items).is_some() {
        for item in v_content.and_then(JsonRef::items).into_iter().flatten() {
            let v_block = Some(item);
            assert_block(v_block, &v_subject)?;
        }
    }
    Ok(())
}
#[allow(unused_parens)]
fn assert_message_content(v_message: Option<JsonRef<'_>>, v_subject: &WireText) -> Result<(), NativeError> {
    if v_message.is_some_and(is_object) {
        assert_content(v_message.and_then(|v| v.member("content")), &v_subject)?;
    }
    Ok(())
}
#[allow(unused_parens)]
pub fn assert_retired_syntax(v_row: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    if !(v_row.is_some_and(is_object)) {
        return Ok(());
    }
    if ((text_is(v_row.and_then(|v| v.member("type")), "tool/code-dispatch-start") || text_is(v_row.and_then(|v| v.member("type")), "tool/code-dispatch")) && v_row.and_then(|v| v.member("ignorable")).and_then(JsonRef::boolean) != Some(true)) {
        return Err(SessionFormatUnsupportedMigrationError(Some(&{ let mut text = WireText::from("format v4 rejects retired event type "); append_js_text(&mut text.0, v_row.and_then(|v| v.member("type")))?; text }), None));
    }
    let v_data = v_row.and_then(|v| v.member("data"));
    if text_is(v_row.and_then(|v| v.member("type")), "request/header") {
        if (!(v_data.is_some_and(is_object)) || !(v_data.and_then(|v| v.member("header")).is_some_and(is_object))) {
            return Err(SessionFormatError(Some(&WireText::from("format v4 request/header requires data and header objects")), None));
        }
        if v_data.and_then(|v| v.member("header")).and_then(|v| v.member("system")).is_some() {
            return Err(SessionFormatError(Some(&WireText::from("format v4 request/header rejects retired header.system")), None));
        }
        return Ok(());
    }
    if !(v_data.is_some_and(is_object)) {
        return Ok(());
    }
    let v_subject = { let mut text = WireText::from("format v4 "); append_js_text(&mut text.0, v_row.and_then(|v| v.member("type")))?; text.0.extend(" at seq ".encode_utf16()); append_js_text(&mut text.0, v_row.and_then(|v| v.member("seq")))?; text.0.extend(" content".encode_utf16()); text };
    if text_is(v_row.and_then(|v| v.member("type")), "user/message") {
        assert_content(v_data.and_then(|v| v.member("content")), &v_subject)?;
    }
    if text_is(v_row.and_then(|v| v.member("type")), "developer/message") || text_is(v_row.and_then(|v| v.member("type")), "assistant/message") || text_is(v_row.and_then(|v| v.member("type")), "team/message/queued") {
        assert_message_content(v_data.and_then(|v| v.member("message")), &v_subject)?;
    }
    if text_is(v_row.and_then(|v| v.member("type")), "agent/inbox/spliced") || text_is(v_row.and_then(|v| v.member("type")), "session/title-llm-request") {
        let v_messages = v_data.and_then(|v| v.member((if text_is(v_row.and_then(|v| v.member("type")), "agent/inbox/spliced") { "inserted" } else { "messages" })));
        if v_messages.and_then(JsonRef::items).is_some() {
            for item in v_messages.and_then(JsonRef::items).into_iter().flatten() {
                let v_message = Some(item);
                assert_message_content(v_message, &v_subject)?;
            }
        }
    }
    if text_is(v_row.and_then(|v| v.member("type")), "compaction/summary") {
        assert_content(v_data.and_then(|v| v.member("summary")), &v_subject)?;
        assert_content(v_data.and_then(|v| v.member("rawOutput")), &v_subject)?;
    }
    if text_is(v_row.and_then(|v| v.member("type")), "tool/ptc-dispatch") {
        assert_content(v_data.and_then(|v| v.member("content")), &v_subject)?;
    }
    if ((text_is(v_row.and_then(|v| v.member("type")), "assistant/message") || text_is(v_row.and_then(|v| v.member("type")), "assistant/attempt")) && v_data.and_then(|v| v.member("stream")).and_then(JsonRef::items).is_some()) {
        for item in v_data.and_then(|v| v.member("stream")).and_then(JsonRef::items).into_iter().flatten() {
            let v_entry = Some(item);
            if (!(v_entry.is_some_and(is_object)) || !text_is(v_entry.and_then(|v| v.member("type")), "chunk")) {
                continue;
            }
            let v_chunk = v_entry.and_then(|v| v.member("chunk"));
            if !(v_chunk.is_some_and(is_object)) {
                continue;
            }
            if text_is(v_chunk.and_then(|v| v.member("type")), "block-end") {
                assert_block(v_chunk.and_then(|v| v.member("block")), &v_subject)?;
            }
            if (text_is(v_chunk.and_then(|v| v.member("type")), "block-start") && text_is(v_chunk.and_then(|v| v.member("blockType")), "tool-result")) {
                return Err(SessionFormatError(Some(&{ let mut text = WireText::from(""); text.0.extend_from_slice(&v_subject.0); text.0.extend(" must not contain a released tool-result wrapper".encode_utf16()); text }), None));
            }
        }
    }
    Ok(())
}
fn selects_payload(name: &str) -> bool { matches!(name, "tool/code-dispatch-start" | "tool/code-dispatch" | "request/header" | "user/message" | "developer/message" | "assistant/message" | "team/message/queued" | "agent/inbox/spliced" | "session/title-llm-request" | "compaction/summary" | "tool/ptc-dispatch" | "assistant/attempt") }
