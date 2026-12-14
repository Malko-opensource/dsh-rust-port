#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_pathFromMeta(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(Projection::Undefined); }
    let slot_0 = field(value, "path", &[112, 97, 116, 104]);
    Ok(if (kind_in(slot_0, 16) && ((slot_0.and_then(JsonRef::text).expect("string guard").0.len() as f64) > (0f64))) { borrowed(slot_0) } else { Projection::Undefined })
}
