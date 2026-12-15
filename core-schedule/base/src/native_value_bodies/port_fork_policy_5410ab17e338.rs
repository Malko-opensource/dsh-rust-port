#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_parseSessionMode(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if (kind_in(value, 1) || kind_in(value, 2)) { return Ok(Projection::Undefined); }
    Ok(if ((text_is(value, &[118, 105, 101, 119])) || (text_is(value, &[119, 114, 105, 116, 101]))) { borrowed(value) } else { Projection::Undefined })
}
