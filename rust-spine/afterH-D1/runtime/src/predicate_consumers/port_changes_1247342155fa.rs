#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_isChangedFile(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if !(crate::native_predicates::port_changes_1247342155fa::f_isRecord(value)?) { return Ok(false); }
    let slot_0 = field(value, "path", &[112, 97, 116, 104]);
    let slot_1 = field(value, "display", &[100, 105, 115, 112, 108, 97, 121]);
    let slot_2 = field(value, "added", &[97, 100, 100, 101, 100]);
    let slot_3 = field(value, "deleted", &[100, 101, 108, 101, 116, 101, 100]);
    let slot_4 = field(value, "binary", &[98, 105, 110, 97, 114, 121]);
    let slot_5 = field(value, "oversized", &[111, 118, 101, 114, 115, 105, 122, 101, 100]);
    Ok((((((((kind_in(slot_0, 16) && ((slot_0.and_then(JsonRef::text).expect("string guard").0.len() as f64) > (0f64))) && kind_in(slot_1, 16)) && ((slot_1.and_then(JsonRef::text).expect("string guard").0.len() as f64) > (0f64))) && slot_2.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && slot_3.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && (kind_in(slot_4, 1) || (slot_4.and_then(JsonRef::boolean) == Some(true)))) && (kind_in(slot_5, 1) || (slot_5.and_then(JsonRef::boolean) == Some(true)))))
}

pub fn f_isChangesSummary(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if !(crate::native_predicates::port_changes_1247342155fa::f_isRecord(value)?) { return Ok(false); }
    let slot_0 = field(value, "turn", &[116, 117, 114, 110]);
    let slot_1 = field(value, "cwd", &[99, 119, 100]);
    let slot_2 = field(value, "files", &[102, 105, 108, 101, 115]);
    let slot_3 = field(value, "total", &[116, 111, 116, 97, 108]);
    let slot_4 = field(value, "added", &[97, 100, 100, 101, 100]);
    let slot_5 = field(value, "deleted", &[100, 101, 108, 101, 116, 101, 100]);
    Ok((((((((slot_0.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0) && ((slot_0.and_then(JsonRef::number).expect("numeric guard")) >= (1f64))) && kind_in(slot_1, 16)) && slot_3.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && slot_4.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && slot_5.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && kind_in(slot_2, 32)) && array_every(slot_2, crate::predicate_consumers::port_changes_1247342155fa::f_isChangedFile)?))
}

pub fn f_isChangesEvent(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((crate::native_predicates::port_changes_1247342155fa::f_isRecord(value)? && field(value, "turn", &[116, 117, 114, 110]).and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && ((field(value, "turn", &[116, 117, 114, 110]).and_then(JsonRef::number).expect("numeric guard")) >= (1f64))))
}
