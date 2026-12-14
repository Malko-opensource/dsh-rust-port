#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_isSearchFileMatches(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(false); }
    let slot_0 = field(value, "path", &[112, 97, 116, 104]);
    let slot_1 = field(value, "matches", &[109, 97, 116, 99, 104, 101, 115]);
    Ok(((kind_in(slot_0, 16) && kind_in(slot_1, 32)) && array_every(slot_1, crate::native_predicates::port_presentation_276090e809d6::f_isSearchLineMatch)?))
}
