//! Session format checks at the durable JSON boundary. Keep physical codec
//! restrictions separate from the fields required of a logical header.
use crate::error_classes::NativeError;
use crate::wire::{JsonKind, WireText};
use crate::wire_json::{JsonRef, WireJson};
include!("session_format_json_contract.rs");

fn label_with(label: &[u16], suffix: &str) -> Vec<u16> {
    let mut result = label.to_vec();
    result.extend(suffix.encode_utf16());
    result
}
fn failure(label: &[u16], suffix: &str) -> NativeError {
    SessionFormatError(Some(&WireText(label_with(label, suffix))), None)
}
fn field<'a>(object: JsonRef<'a>, key: &str) -> Option<JsonRef<'a>> {
    object.field(&key.encode_utf16().collect::<Vec<_>>())
}
pub fn count(value: Option<JsonRef<'_>>, label: &[u16]) -> Result<u64, NativeError> {
    value
        .and_then(JsonRef::number)
        .filter(|&n| valid_count(n))
        .map(|n| n as u64)
        .ok_or_else(|| failure(label, COUNT_ERROR))
}
pub fn numeric_version(value: f64, label: &[u16]) -> Result<f64, NativeError> {
    valid_count(value).then_some(value).ok_or_else(|| failure(label, COUNT_ERROR))
}
pub fn safe_integer(value: Option<JsonRef<'_>>, label: &[u16]) -> Result<i64, NativeError> {
    value
        .and_then(JsonRef::number)
        .filter(|&n| valid_integer(n))
        .map(|n| n as i64)
        .ok_or_else(|| failure(label, INTEGER_ERROR))
}
pub fn version(value: Option<JsonRef<'_>>, label: Option<&[u16]>) -> Result<u64, NativeError> {
    match label {
        Some(label) => count(value, label),
        None => count(value, &WireText::from(VERSION_LABEL).0),
    }
}
pub fn is_object(value: JsonRef<'_>) -> bool {
    value.kind() == JsonKind::Object
}
pub fn inspect_version(root: JsonRef<'_>) -> Result<u64, NativeError> {
    if !is_object(root) {
        return Err(failure(&[], OBJECT_ERROR));
    }
    version(field(root, VERSION_FIELD), None)
}
pub fn snapshot(value: &WireJson, label: Option<&[u16]>) -> Result<WireJson, NativeError> {
    if value.is_lossless() {
        return Ok(value.clone());
    }
    let default = WireText::from(VALUE_LABEL);
    Err(failure(label.unwrap_or(&default.0), SNAPSHOT_ERROR))
}
pub fn snapshot_header(value: &WireJson, label: Option<&[u16]>) -> Result<WireJson, NativeError> {
    let default = WireText::from(HEADER_LABEL);
    let label = label.unwrap_or(&default.0);
    let detached = snapshot(value, Some(label))?;
    let root = detached.root();
    if !is_object(root) {
        return Err(failure(label, HEADER_OBJECT_ERROR));
    }
    check_header_fields(root, label)?;
    Ok(detached)
}
