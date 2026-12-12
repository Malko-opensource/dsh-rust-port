#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isFileDiff(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(false); }
    let slot_0 = field(value, "path", &[112, 97, 116, 104]);
    let slot_1 = field(value, "oldText", &[111, 108, 100, 84, 101, 120, 116]);
    let slot_2 = field(value, "newText", &[110, 101, 119, 84, 101, 120, 116]);
    Ok(((kind_in(slot_0, 16) && (kind_in(slot_1, 2) || kind_in(slot_1, 16))) && kind_in(slot_2, 16)))
}

pub fn f_stoppedFromMeta(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))) && (field(value, "stopped", &[115, 116, 111, 112, 112, 101, 100]).and_then(JsonRef::boolean) == Some(true))))
}
