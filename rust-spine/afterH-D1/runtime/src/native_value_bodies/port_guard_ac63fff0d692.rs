#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_pluginName(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    let slot_0 = required_field(value, "name", &[110, 97, 109, 101])?;
    if (kind_in(slot_0, 16) && ((slot_0.and_then(JsonRef::text).expect("string guard").0.len() as f64) > (0f64))) { return Ok(borrowed(slot_0)); }
    Ok(Projection::Text(&[60, 97, 110, 111, 110, 121, 109, 111, 117, 115, 62]))
}
