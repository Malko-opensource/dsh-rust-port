//! Native V4 message attribution and developer-metadata checks at the storage boundary.
use crate::error_classes::{port_error_2b1f39772361::SessionFormatError, NativeError};
use crate::session_format_json::{count, is_object};
use crate::wire::{JsonKind, WireText};
use crate::wire_json::{JsonRef, WireJson};
use serde_json::value::RawValue;

type Value<'a> = Option<JsonRef<'a>>;
type Result = std::result::Result<(), NativeError>;

enum Slot {
    Data,
    One(&'static str),
    Many(&'static str),
}
include!("message_owner_contract.rs");

fn field<'a>(parent: Value<'a>, key: &str) -> Value<'a> {
    parent.and_then(|v| v.member(key))
}
fn equals(value: Value<'_>, label: &str) -> bool {
    value
        .and_then(JsonRef::text)
        .is_some_and(|s| s.0.iter().copied().eq(label.encode_utf16()))
}
fn nonempty(value: Value<'_>) -> bool {
    value
        .and_then(JsonRef::text)
        .is_some_and(|s| !s.0.is_empty())
}
fn failure(message: &str) -> NativeError {
    SessionFormatError(Some(&WireText::from(message)), None)
}
fn name(row: Value<'_>) -> Option<String> {
    String::from_utf16(&field(row, "type")?.text()?.0).ok()
}

fn has_producer(message: Value<'_>) -> bool {
    let kind = field(field(message, "source"), "kind");
    nonempty(kind) && !equals(kind, "plugin")
}
fn source(message: Value<'_>) -> Result {
    if !has_producer(message) {
        return Err(failure(BAD_SOURCE));
    }
    Ok(())
}
fn retired_source(message: Value<'_>) -> Result {
    if equals(field(field(message, "source"), "kind"), "plugin") {
        source(message)
    } else {
        Ok(())
    }
}

fn visit(name: &str, data: Value<'_>, strict: bool, check: impl Fn(Value<'_>) -> Result) -> Result {
    if !data.is_some_and(is_object) {
        return Ok(());
    }
    let slot = if strict {
        logical_source_slot(name)
    } else {
        physical_source_slot(name)
    };
    match slot {
        Some(Slot::Data) => check(data)?,
        Some(Slot::One(key)) => {
            let child = field(data, key);
            if child.is_some_and(is_object) {
                check(child)?;
            } else if strict {
                return Err(failure(&format!("{name}{ONE_MESSAGE}")));
            }
        }
        Some(Slot::Many(key)) => {
            if let Some(items) = field(data, key).and_then(JsonRef::items) {
                for item in items {
                    if is_object(item) {
                        check(Some(item))?;
                    } else if strict {
                        return Err(failure(&format!("{name}{MESSAGE_OBJECTS}")));
                    }
                }
            } else if strict {
                return Err(failure(&format!("{name}{MESSAGE_ARRAY}")));
            }
        }
        None => {}
    }
    Ok(())
}

fn tool_change(block: Value<'_>, developer: bool) -> std::result::Result<bool, NativeError> {
    let tag = field(block, "type");
    let kind = if equals(tag, "tool-addition") {
        "tool-addition"
    } else if equals(tag, "tool-removal") {
        "tool-removal"
    } else {
        return Ok(false);
    };
    if !developer {
        return Err(failure(&change_role(kind)));
    }
    if !nonempty(field(block, "toolName")) {
        return Err(failure(&change_name(kind)));
    }
    if kind == "tool-addition" && field(block, "tool").is_some() {
        return Err(failure(INLINE_TOOL));
    }
    Ok(kind == "tool-addition")
}

fn content(value: Value<'_>, developer: bool) -> std::result::Result<bool, NativeError> {
    let mut additions = false;
    if let Some(items) = value.and_then(JsonRef::items) {
        for item in items {
            additions |= tool_change(Some(item), developer)?;
        }
    }
    Ok(additions)
}
fn ordinary(message: Value<'_>) -> Result {
    if equals(field(message, "role"), "developer") {
        return Err(failure(ORDINARY_ROLE));
    }
    content(field(message, "content"), false)?;
    Ok(())
}

pub(super) fn checks_event(name: &str) -> bool {
    participates(name)
}

fn developer_message(data: Value<'_>) -> Result {
    if !data.is_some_and(is_object) {
        return Err(failure(DEVELOPER_DATA));
    }
    let message = field(data, "message");
    if !equals(field(message, "role"), "developer") {
        return Err(failure(DEVELOPER_MESSAGE));
    }
    for &key in COORDINATES {
        let subject = format!("developer/message {key}");
        if count(field(data, key), &WireText::from(subject.as_str()).0)? == 0 {
            return Err(failure(&positive_coordinate(key)));
        }
    }
    let blocks = field(message, "content");
    let additions = content(blocks, true)?;
    if !nonempty(field(message, "id"))
        || blocks.and_then(JsonRef::items).is_none()
        || !has_producer(message)
    {
        return Err(failure(BAD_DEVELOPER));
    }
    let header = field(data, "headerSeq");
    if additions {
        count(header, &WireText::from("developer/message headerSeq").0)?;
    } else if header.is_some() {
        return Err(failure(UNEXPECTED_HEADER));
    }
    Ok(())
}

fn developer(name: &str, data: Value<'_>) -> Result {
    if name == "developer/message" {
        return developer_message(data);
    }
    if !data.is_some_and(is_object) {
        return Ok(());
    }
    visit(name, data, false, ordinary)?;
    if name == "compaction/summary" {
        content(field(data, "summary"), false)?;
        content(field(data, "rawOutput"), false)?;
    }
    if matches!(name, "assistant/message" | "assistant/attempt") {
        if let Some(stream) = field(data, "stream").and_then(JsonRef::items) {
            for entry in stream {
                if !equals(entry.member("type"), "chunk") {
                    continue;
                }
                let chunk = entry.member("chunk");
                let tag = field(chunk, "type");
                if equals(tag, "block-end") {
                    tool_change(field(chunk, "block"), false)?;
                }
                if equals(tag, "block-start") {
                    let kind = field(chunk, "blockType");
                    if equals(kind, "tool-addition") || equals(kind, "tool-removal") {
                        return Err(failure(STREAM_CHANGE));
                    }
                }
            }
        }
    }
    if name == "request/header" {
        if let Some(tools) = field(field(data, "header"), "tools").and_then(JsonRef::items) {
            for tool in tools {
                if let Some(defer) = tool.member("deferLoading") {
                    if defer.boolean() != Some(true) {
                        return Err(failure(DEFER_LOADING));
                    }
                }
            }
        }
    }
    Ok(())
}

fn typed_event(row: Value<'_>) -> std::result::Result<(String, Value<'_>), NativeError> {
    if row.is_none_or(|v| v.kind() == JsonKind::Null) {
        return Err(super::tool_results::type_error(if row.is_none() {
            "Cannot read properties of undefined (reading 'data')"
        } else {
            "Cannot read properties of null (reading 'data')"
        }));
    }
    Ok((name(row).unwrap_or_default(), field(row, "data")))
}
pub fn assert_developer_data(row: Value<'_>) -> Result {
    let (name, data) = typed_event(row)?;
    developer(&name, data)
}
pub fn assert_message_sources(row: Value<'_>) -> Result {
    let (name, data) = typed_event(row)?;
    visit(&name, data, true, source)
}
pub fn assert_source_row_admission(row: Value<'_>) -> Result {
    visit(
        &name(row).unwrap_or_default(),
        field(row, "data"),
        false,
        retired_source,
    )
}

pub(crate) fn check_payload(
    name: &str,
    raw: Option<&RawValue>,
    strict: bool,
) -> std::result::Result<(), String> {
    if !participates(name) {
        return Ok(());
    }
    let doc = raw.map(WireJson::from_raw).transpose()?;
    let data = doc.as_ref().map(WireJson::root);
    developer(name, data)
        .and_then(|()| {
            if strict {
                visit(name, data, true, source)
            } else {
                visit(name, data, false, retired_source)
            }
        })
        .map_err(|e| e.message_string())
}

/// Check attribution only for a row admitted to the contiguous V4 prefix.
/// The scanner retains this result until it has classified all physical rows.
pub(crate) fn source_of_accepted_row(
    name: &str,
    raw: Option<&RawValue>,
) -> std::result::Result<(), String> {
    if logical_source_slot(name).is_none() {
        return Ok(());
    }
    let doc = raw.map(WireJson::from_raw).transpose()?;
    visit(name, doc.as_ref().map(WireJson::root), true, source).map_err(|e| e.message_string())
}
