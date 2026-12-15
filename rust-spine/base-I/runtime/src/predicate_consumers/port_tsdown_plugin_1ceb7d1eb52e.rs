#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_parseRemoteArtifact(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if (((!(crate::native_predicates::port_tsdown_plugin_1ceb7d1eb52e::f_isRecord(value)?) || !(kind_in(field(value, "js", &[106, 115]), 16))) || !(kind_in(field(value, "dts", &[100, 116, 115]), 16))) || !(kind_in(field(value, "dtsMap", &[100, 116, 115, 77, 97, 112]), 16))) { return Ok(Projection::Undefined); }
    Ok(Projection::Object(vec![("js", Projection::borrow(field(value, "js", &[106, 115]))), ("dts", Projection::borrow(field(value, "dts", &[100, 116, 115]))), ("dtsMap", Projection::borrow(field(value, "dtsMap", &[100, 116, 115, 77, 97, 112])))]))
}
