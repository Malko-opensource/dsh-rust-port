#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_requestedRpcId(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if !(crate::native_predicates::port_wire_json_6811d2ddbe83::f_isRecord(value)?) { return Ok(Projection::Undefined); }
    Ok(if (kind_in(field(value, "rpcId", &[114, 112, 99, 73, 100]), 16) && !((text_is(field(value, "rpcId", &[114, 112, 99, 73, 100]), &[])))) { Projection::borrow(field(value, "rpcId", &[114, 112, 99, 73, 100])) } else { Projection::Undefined })
}

pub fn f_isViewerAssetBody(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((crate::native_predicates::port_wire_json_6811d2ddbe83::f_isRecord(value)? && kind_in(field(value, "contentType", &[99, 111, 110, 116, 101, 110, 116, 84, 121, 112, 101]), 16)) && kind_in(field(value, "base64", &[98, 97, 115, 101, 54, 52]), 16)))
}
