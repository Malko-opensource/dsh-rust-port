#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_entryFromFs(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("name", borrowed(required_field(value, "name", &[110, 97, 109, 101])?)), ("type", borrowed(required_field(value, "type", &[116, 121, 112, 101])?)), ("path", borrowed(required_field(required_field(value, "target", &[116, 97, 114, 103, 101, 116])?, "displayPath", &[100, 105, 115, 112, 108, 97, 121, 80, 97, 116, 104])?))]))
}

pub fn f_optionalMetadata(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    let slot_0 = required_field(value, "metadata", &[109, 101, 116, 97, 100, 97, 116, 97])?;
    if ((kind_in(slot_0, 98) && !(kind_in(slot_0, 2))) && !(kind_in(slot_0, 32))) { return Ok(Projection::Object(vec![("metadata", borrowed(slot_0))])); }
    Ok(Projection::Object(vec![]))
}
