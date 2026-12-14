#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_rejectedCommandShareId(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if !(crate::native_predicates::port_tunnel_protocol_ef7581a6b8cd::f_isRecord(value)?) { return Ok(Projection::Undefined); }
    if (kind_in(field(value, "shareId", &[115, 104, 97, 114, 101, 73, 100]), 16) && !((text_is(field(value, "shareId", &[115, 104, 97, 114, 101, 73, 100]), &[])))) { return Ok(Projection::borrow(field(value, "shareId", &[115, 104, 97, 114, 101, 73, 100]))); }
    let slot_0 = field(value, "share", &[115, 104, 97, 114, 101]);
    if ((crate::native_predicates::port_tunnel_protocol_ef7581a6b8cd::f_isRecord(slot_0)? && kind_in(field(slot_0, "shareId", &[115, 104, 97, 114, 101, 73, 100]), 16)) && !((text_is(field(slot_0, "shareId", &[115, 104, 97, 114, 101, 73, 100]), &[])))) { return Ok(Projection::borrow(field(slot_0, "shareId", &[115, 104, 97, 114, 101, 73, 100]))); }
    Ok(Projection::Undefined)
}
