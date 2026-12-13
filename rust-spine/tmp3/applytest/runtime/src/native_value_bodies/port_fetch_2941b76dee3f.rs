#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_presentFetchCall(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("card", Projection::Text(&[103, 101, 110, 101, 114, 105, 99])), ("title", borrowed(required_field(value, "url", &[117, 114, 108])?)), ("kind", Projection::Text(&[102, 101, 116, 99, 104])), ("rawInput", borrowed(required_field(value, "url", &[117, 114, 108])?))]))
}

pub fn f_fetchMetaFromResult(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(Projection::Undefined); }
    let slot_0 = field(value, "url", &[117, 114, 108]);
    let slot_1 = field(value, "statusCode", &[115, 116, 97, 116, 117, 115, 67, 111, 100, 101]);
    let slot_2 = field(value, "truncated", &[116, 114, 117, 110, 99, 97, 116, 101, 100]);
    if ((!(kind_in(slot_0, 16)) || !(kind_in(slot_1, 8))) || !(kind_in(slot_2, 4))) { return Ok(Projection::Undefined); }
    Ok(Projection::Object(vec![("url", borrowed(slot_0)), ("statusCode", borrowed(slot_1)), ("truncated", borrowed(slot_2))]))
}
