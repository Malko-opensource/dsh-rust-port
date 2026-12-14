#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_attrsOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(value, "attrs", &[97, 116, 116, 114, 115])?))
}
