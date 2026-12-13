#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_isStoredMessage(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if !(crate::native_predicates::port_state_fedb24ae241e::f_isStoredRecord(value)?) { return Ok(false); }
    Ok(((((((kind_in(field(value, "key", &[107, 101, 121]), 16) && kind_in(field(value, "seq", &[115, 101, 113]), 8)) && kind_in(field(value, "text", &[116, 101, 120, 116]), 16)) && crate::native_predicates::port_state_fedb24ae241e::f_isStoredRecord(field(value, "chat", &[99, 104, 97, 116]))?) && kind_in(field(field(value, "chat", &[99, 104, 97, 116]), "key", &[107, 101, 121]), 16)) && crate::native_predicates::port_state_fedb24ae241e::f_isStoredRecord(field(value, "sender", &[115, 101, 110, 100, 101, 114]))?) && !(kind_in(field(value, "content", &[99, 111, 110, 116, 101, 110, 116]), 1))))
}

pub fn f_isStoredOutcome(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if !(crate::native_predicates::port_state_fedb24ae241e::f_isStoredRecord(value)?) { return Ok(false); }
    if (text_is(field(value, "kind", &[107, 105, 110, 100]), &[104, 97, 110, 100, 108, 101, 100])) { return Ok((kind_in(field(value, "by", &[98, 121]), 16) && (kind_in(field(value, "sessions", &[115, 101, 115, 115, 105, 111, 110, 115]), 1) || kind_in(field(value, "sessions", &[115, 101, 115, 115, 105, 111, 110, 115]), 32)))); }
    Ok(((text_is(field(value, "kind", &[107, 105, 110, 100]), &[105, 103, 110, 111, 114, 101, 100])) && (kind_in(field(value, "reason", &[114, 101, 97, 115, 111, 110]), 1) || kind_in(field(value, "reason", &[114, 101, 97, 115, 111, 110]), 16))))
}
