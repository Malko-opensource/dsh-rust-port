#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_optionalParent(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(value, "parent", &[112, 97, 114, 101, 110, 116])?))
}

pub fn f_declarationName(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(required_field(value, "name", &[110, 97, 109, 101])?, "text", &[116, 101, 120, 116])?))
}
