#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_isModelInvocable(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(required_field(value, "invocation", &[105, 110, 118, 111, 99, 97, 116, 105, 111, 110])?, "modelInvocable", &[109, 111, 100, 101, 108, 73, 110, 118, 111, 99, 97, 98, 108, 101])?))
}

pub fn f_isUserInvocable(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(required_field(value, "invocation", &[105, 110, 118, 111, 99, 97, 116, 105, 111, 110])?, "userInvocable", &[117, 115, 101, 114, 73, 110, 118, 111, 99, 97, 98, 108, 101])?))
}
