#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_commandIn(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || !(field(value, "command", &[99, 111, 109, 109, 97, 110, 100]).is_some())) { return Ok(Projection::Undefined); }
    Ok(if kind_in(field(value, "command", &[99, 111, 109, 109, 97, 110, 100]), 16) { borrowed(field(value, "command", &[99, 111, 109, 109, 97, 110, 100])) } else { Projection::Undefined })
}
