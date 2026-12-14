//! Released physical and detached V4 row checks over the original UTF-16 JSON fields.
use super::{message_owners, system_message_fields, tool_results};
use crate::{
    error_classes::{port_error_2b1f39772361::{SessionFormatError, SessionFormatUnsupportedMigrationError}, NativeError},
    session_format_json::is_object,
    session_history::Fields,
    wire::WireText,
    wire_json::{JsonRef, WireJson},
};
use serde_json::value::RawValue;
use tool_results::append_js_text;

fn text_is(value: Option<JsonRef<'_>>, literal: &str) -> bool {
    value.and_then(JsonRef::text).is_some_and(|text| text.0.iter().copied().eq(literal.encode_utf16()))
}

include!("retired_syntax_contract.rs");

fn structural(row: Option<JsonRef<'_>>) -> Result<(), NativeError> {
    assert_retired_syntax(row)?;
    system_message_fields::assert_system_message_fields(row)?;
    if text_is(row.and_then(|r| r.member("type")), "tool/result") {
        tool_results::assert_tool_result_message(row)?;
        tool_results::assert_fork_result(row)?;
    }
    Ok(())
}

/// The installed Session vocabulary recognizes developer/message, including ignorable rows.
fn physical(row: JsonRef<'_>) -> Result<(), NativeError> {
    let row = Some(row);
    message_owners::assert_developer_data(row)?;
    message_owners::assert_source_row_admission(row)?;
    structural(row)
}

pub(crate) fn stored_fields(name: &str, fields: &Fields, original: Option<&str>) -> Result<(), String> {
    // Even an opaque event with an object payload evaluates String(type) and String(seq).
    // JSON scalars cannot throw during that conversion. Arrays can contain objects
    // which shadow toString. The discarded subject then has no other observable effect.
    let nested = |key| fields.get(key).is_some_and(|v| matches!(v.get().as_bytes().first(), Some(b'[' | b'{')));
    if !selects_payload(name) && !message_owners::checks_event(name)
        && !(fields.get("data").is_some_and(|v| v.get().starts_with('{')) && (nested("type") || nested("seq"))) {
        return Ok(());
    }
    let encoded;
    let raw: &RawValue = if let Some(line) = original {
        serde_json::from_str(line).map_err(|err| err.to_string())?
    } else {
        encoded = serde_json::value::to_raw_value(fields).map_err(|err| err.to_string())?;
        &encoded
    };
    physical(WireJson::from_raw(raw)?.root()).map_err(|e| e.message_string())
}

/// Detached admission has already established a string kind and dense numeric seq.
/// The next artifact pass owns developer metadata and attribution after seed framing.
pub(super) fn detached(name: &str, raw: &RawValue) -> Result<(), String> {
    if !selects_payload(name) && !matches!(name, "system/message" | "tool/result") {
        return Ok(());
    }
    structural(Some(WireJson::from_raw(raw)?.root())).map_err(|e| e.message_string())
}
