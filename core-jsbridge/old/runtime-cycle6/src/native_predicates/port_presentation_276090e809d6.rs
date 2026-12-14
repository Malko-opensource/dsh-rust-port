#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isSearchLineMatch(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(false); }
    let slot_0 = field(value, "lineNumber", &[108, 105, 110, 101, 78, 117, 109, 98, 101, 114]);
    let slot_1 = field(value, "line", &[108, 105, 110, 101]);
    Ok((kind_in(slot_0, 8) && kind_in(slot_1, 16)))
}
