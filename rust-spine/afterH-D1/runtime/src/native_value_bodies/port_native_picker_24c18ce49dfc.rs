#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_errorCode(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || !(field(value, "code", &[99, 111, 100, 101]).is_some())) { return Ok(Projection::Undefined); }
    let slot_0 = field(value, "code", &[99, 111, 100, 101]);
    Ok(if (kind_in(slot_0, 16) || kind_in(slot_0, 8)) { borrowed(slot_0) } else { Projection::Undefined })
}
