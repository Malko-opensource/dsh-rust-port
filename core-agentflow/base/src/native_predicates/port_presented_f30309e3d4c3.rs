#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isPresentedHost(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (!(kind_in(value, 98)) || kind_in(value, 2)) { return Ok(false); }
    let slot_0 = value;
    Ok(((kind_in(field(slot_0, "name", &[110, 97, 109, 101]), 16) && kind_in(field(slot_0, "available", &[97, 118, 97, 105, 108, 97, 98, 108, 101]), 4)) && (((kind_in(field(slot_0, "fileManager", &[102, 105, 108, 101, 77, 97, 110, 97, 103, 101, 114]), 2) || (text_is(field(slot_0, "fileManager", &[102, 105, 108, 101, 77, 97, 110, 97, 103, 101, 114]), &[102, 105, 110, 100, 101, 114]))) || (text_is(field(slot_0, "fileManager", &[102, 105, 108, 101, 77, 97, 110, 97, 103, 101, 114]), &[101, 120, 112, 108, 111, 114, 101, 114]))) || (text_is(field(slot_0, "fileManager", &[102, 105, 108, 101, 77, 97, 110, 97, 103, 101, 114]), &[100, 105, 114, 101, 99, 116, 111, 114, 121])))))
}

pub fn f_isPresentedData(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(false); }
    let slot_0 = field(value, "turn", &[116, 117, 114, 110]);
    let slot_1 = field(value, "callId", &[99, 97, 108, 108, 73, 100]);
    let slot_2 = field(value, "files", &[102, 105, 108, 101, 115]);
    Ok((((((kind_in(slot_0, 8) && slot_0.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && ((slot_0.and_then(JsonRef::number).expect("numeric guard")) >= (1f64))) && kind_in(slot_1, 16)) && ((slot_1.and_then(JsonRef::text).expect("string guard").0.len() as f64) > (0f64))) && kind_in(slot_2, 32)))
}
