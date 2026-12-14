//! Durable first-class result messages. Only JSON message fields are interpreted.
use crate::error_classes::{port_error_2b1f39772361::SessionFormatError, NativeError};
use crate::session_format_json::is_object;
use crate::wire::{JsonKind, WireText};
use crate::wire_json::JsonRef;

include!("tool_result_contract.rs");

fn equal(value: Option<JsonRef<'_>>, expected: &str) -> bool {
    value
        .and_then(JsonRef::text)
        .is_some_and(|s| s.0.iter().copied().eq(expected.encode_utf16()))
}

fn field_failure(subject: &WireText, suffix: &str) -> NativeError {
    let mut message = subject.clone();
    message.0.extend(suffix.encode_utf16());
    SessionFormatError(Some(&message), None)
}

pub(super) fn type_error(text: &str) -> NativeError {
    NativeError::new(
        "ECMAScript",
        "TypeError",
        false,
        text.into(),
        None,
        [("name", Some("TypeError".into()))],
    )
}
fn null_event(is_null: bool) -> NativeError {
    type_error(if is_null {
        "Cannot read properties of null (reading 'type')"
    } else {
        "Cannot read properties of undefined (reading 'type')"
    })
}

// Both validators evaluate a JS string interpolation before their field checks.
// Preserve abrupt object conversion, array join semantics and lone UTF-16 units.
pub(super) fn append_js_text(out: &mut Vec<u16>, value: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    let Some(root) = value else {
        out.extend("undefined".encode_utf16());
        return Ok(());
    };
    enum Part<'a> {
        Value(JsonRef<'a>),
        Comma,
    }
    let mut stack = vec![Part::Value(root)];
    while let Some(part) = stack.pop() {
        let Part::Value(value) = part else {
            out.push(u16::from(b','));
            continue;
        };
        match value.kind() {
            JsonKind::Null => out.extend("null".encode_utf16()),
            JsonKind::Text => out.extend_from_slice(&value.text().unwrap().0),
            JsonKind::Bool => out.extend(
                if value.boolean() == Some(true) {
                    "true"
                } else {
                    "false"
                }
                .encode_utf16(),
            ),
            JsonKind::Number => {
                out.extend(crate::scalar_ops::number_text(value.number().unwrap()).encode_utf16())
            }
            JsonKind::Object => {
                if value.member("toString").is_some() {
                    return Err(type_error("Cannot convert object to primitive value"));
                }
                out.extend("[object Object]".encode_utf16());
            }
            JsonKind::Array => {
                for (index, item) in value.items().unwrap().enumerate().rev() {
                    if item.kind() != JsonKind::Null {
                        stack.push(Part::Value(item));
                    }
                    if index != 0 {
                        stack.push(Part::Comma);
                    }
                }
            }
        }
    }
    Ok(())
}

// The decimal regex and safe-integer test in the original admit a single zero
// or a leading nonzero ASCII digit followed by ASCII digits, up to 2^53 - 1.
fn identity_sequence(suffix: &[u16]) -> Option<f64> {
    if suffix.is_empty() || (suffix.len() != 1 && suffix[0] == u16::from(b'0')) {
        return None;
    }
    let mut number = 0_u64;
    for &unit in suffix {
        let digit = unit.checked_sub(u16::from(b'0')).filter(|&d| d <= 9)?;
        number = number * 10 + u64::from(digit);
        if number > (1_u64 << 53) - 1 {
            return None;
        }
    }
    Some(number as f64)
}

fn only_item(value: Option<JsonRef<'_>>) -> Option<JsonRef<'_>> {
    let mut items = value?.items()?;
    if items.len() == 1 {
        items.next()
    } else {
        None
    }
}

/// Validate the identity and persisted text of a fork-generated not-started result.
pub fn assert_fork_result(row: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    let Some(row) = row.filter(|r| equal(r.member("type"), "tool/result")) else {
        return Ok(());
    };
    let data = row.member("data");
    let error = data.and_then(|d| d.member("error"));
    let message = data.and_then(|d| d.member("message"));
    if !equal(error.and_then(|e| e.member("code")), "TOOL_NOT_STARTED") {
        return Ok(());
    }
    let marker: Vec<_> = "forked-tool-result-".encode_utf16().collect();
    let Some(id) = message
        .and_then(|m| m.member("id"))
        .and_then(JsonRef::text)
        .filter(|s| s.0.starts_with(&marker))
    else {
        return Ok(());
    };
    let message = message.expect("id is a message field");
    let source = message.member("source");
    let call = source.and_then(|s| s.member("callId"));
    let mut prefix = marker;
    append_js_text(&mut prefix, call)?;
    prefix.push(u16::from(b'-'));
    let invalid = || SessionFormatError(Some(&WireText::from(FORK_ERROR)), None);
    let Some(call) = call.and_then(JsonRef::text) else {
        return Err(invalid());
    };
    let seq =
        id.0.strip_prefix(prefix.as_slice())
            .and_then(identity_sequence)
            .ok_or_else(invalid)?;
    let current = row.member("seq").and_then(JsonRef::number);
    let operation = row.member("surfaceOp");
    let sources = row.member("sourceEventSeqs");
    let valid_position = if equal(operation.and_then(|op| op.member("op")), "replace") {
        current.is_some_and(|current| seq < current)
            && only_item(sources).and_then(JsonRef::number) == Some(seq)
    } else {
        current == Some(seq) && sources.is_none() && equal(operation, "append")
    };
    let text = only_item(message.member("content"));
    if !valid_position
        || !equal(error.and_then(|e| e.member("name")), "ToolNotStartedError")
        || !equal(message.member("role"), "tool")
        || message.member("isError").and_then(JsonRef::boolean) != Some(true)
        || message.member("toolCallId").and_then(JsonRef::text) != Some(call)
        || !equal(source.and_then(|s| s.member("kind")), "tool")
        || !equal(text.and_then(|b| b.member("type")), "text")
        || text
            .and_then(|b| b.member("text"))
            .and_then(JsonRef::text)
            .is_none()
    {
        return Err(invalid());
    }
    Ok(())
}

