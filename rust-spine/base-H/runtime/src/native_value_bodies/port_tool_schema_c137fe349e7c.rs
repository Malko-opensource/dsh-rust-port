#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_literals(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if !(kind_in(required_field(value, "const", &[99, 111, 110, 115, 116])?, 1)) { return Ok(Projection::Array(vec![borrowed(required_field(value, "const", &[99, 111, 110, 115, 116])?)])); }
    Ok(borrowed(required_field(value, "enum", &[101, 110, 117, 109])?))
}
