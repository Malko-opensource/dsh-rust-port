#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_isForkRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (!(kind_in(value, 98)) || kind_in(value, 2)) { return Ok(false); }
    let slot_0 = value;
    Ok(((((((((((kind_in(field(slot_0, "childSessionId", &[99, 104, 105, 108, 100, 83, 101, 115, 115, 105, 111, 110, 73, 100]), 16) && !((text_is(field(slot_0, "childSessionId", &[99, 104, 105, 108, 100, 83, 101, 115, 115, 105, 111, 110, 73, 100]), &[])))) && kind_in(field(slot_0, "shareId", &[115, 104, 97, 114, 101, 73, 100]), 16)) && !((text_is(field(slot_0, "shareId", &[115, 104, 97, 114, 101, 73, 100]), &[])))) && kind_in(field(slot_0, "sourceSessionId", &[115, 111, 117, 114, 99, 101, 83, 101, 115, 115, 105, 111, 110, 73, 100]), 16)) && !((text_is(field(slot_0, "sourceSessionId", &[115, 111, 117, 114, 99, 101, 83, 101, 115, 115, 105, 111, 110, 73, 100]), &[])))) && kind_in(field(slot_0, "boundary", &[98, 111, 117, 110, 100, 97, 114, 121]), 8)) && field(slot_0, "boundary", &[98, 111, 117, 110, 100, 97, 114, 121]).and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && crate::native_predicates::port_fork_registry_6c089e878690::f_isForkCreator(field(slot_0, "creator", &[99, 114, 101, 97, 116, 111, 114]))?) && kind_in(field(slot_0, "createdAt", &[99, 114, 101, 97, 116, 101, 100, 65, 116]), 16)) && (kind_in(field(slot_0, "revokedAt", &[114, 101, 118, 111, 107, 101, 100, 65, 116]), 1) || kind_in(field(slot_0, "revokedAt", &[114, 101, 118, 111, 107, 101, 100, 65, 116]), 16))))
}
