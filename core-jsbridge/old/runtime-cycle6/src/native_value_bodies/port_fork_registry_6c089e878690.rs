#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_readForkOperation(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if (!(kind_in(value, 98)) || kind_in(value, 2)) { return Ok(Projection::Undefined); }
    let slot_0 = value;
    if (!(kind_in(field(slot_0, "key", &[107, 101, 121]), 16)) || (text_is(field(slot_0, "key", &[107, 101, 121]), &[]))) { return Ok(Projection::Undefined); }
    if !(kind_in(field(slot_0, "childSessionId", &[99, 104, 105, 108, 100, 83, 101, 115, 115, 105, 111, 110, 73, 100]), 16)) { return Ok(Projection::Undefined); }
    if (!(kind_in(field(slot_0, "boundary", &[98, 111, 117, 110, 100, 97, 114, 121]), 8)) || !(field(slot_0, "boundary", &[98, 111, 117, 110, 100, 97, 114, 121]).and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0))) { return Ok(Projection::Undefined); }
    Ok(Projection::Object(vec![("key", borrowed(field(slot_0, "key", &[107, 101, 121]))), ("childSessionId", borrowed(field(slot_0, "childSessionId", &[99, 104, 105, 108, 100, 83, 101, 115, 115, 105, 111, 110, 73, 100]))), ("boundary", borrowed(field(slot_0, "boundary", &[98, 111, 117, 110, 100, 97, 114, 121]))), ("ready", Projection::Bool((field(slot_0, "ready", &[114, 101, 97, 100, 121]).and_then(JsonRef::boolean) == Some(true)))), ("status", if kind_in(field(slot_0, "status", &[115, 116, 97, 116, 117, 115]), 8) { borrowed(field(slot_0, "status", &[115, 116, 97, 116, 117, 115])) } else { Projection::Number(0f64) }), ("body", borrowed(field(slot_0, "body", &[98, 111, 100, 121])))]))
}
