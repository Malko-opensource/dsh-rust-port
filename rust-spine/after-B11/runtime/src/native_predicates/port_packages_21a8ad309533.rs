#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isObject(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))))
}

pub fn f_isPrivate(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((field(value, "private", &[112, 114, 105, 118, 97, 116, 101]).and_then(JsonRef::boolean) == Some(true)))
}
