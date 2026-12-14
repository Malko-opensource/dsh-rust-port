// Generated from the durable Session JSON boundary.
use crate::error_classes::port_error_2b1f39772361::SessionFormatError;
const VERSION_LABEL: &str = "Session format version";
const HEADER_LABEL: &str = "Session header";
const VALUE_LABEL: &str = "Session value";
const OBJECT_ERROR: &str = "Session header must be a JSON object";
const SNAPSHOT_ERROR: &str = " is not lossless JSON";
const HEADER_OBJECT_ERROR: &str = " must be a JSON object";
const VERSION_FIELD: &str = "version";
pub(crate) fn valid_count(value: f64) -> bool { !(value.fract() != 0.0 || value.abs() > 9_007_199_254_740_991.0 || value < 0.0 || value.to_bits() == (-0.0f64).to_bits()) }
const COUNT_ERROR: &str = " must be a non-negative safe integer";
pub(crate) fn valid_integer(value: f64) -> bool { !(value.fract() != 0.0 || value.abs() > 9_007_199_254_740_991.0 || value.to_bits() == (-0.0f64).to_bits()) }
const INTEGER_ERROR: &str = " must be a safe integer";
fn check_header_fields(root: JsonRef<'_>, label: &[u16]) -> Result<(), NativeError> {
    inspect_version(root)?;
    if field(root,"id").map(JsonRef::kind) != Some(JsonKind::Text) { return Err(failure(label," id must be a string")); }
    count(field(root,"createdAt"), &label_with(label," createdAt"))?;
    if field(root,"isSeeded").map(JsonRef::kind) != Some(JsonKind::Bool) { return Err(failure(label," isSeeded must be a boolean")); }
    count(field(root,"delegationDepth"), &label_with(label," delegationDepth"))?;
    Ok(())
}
