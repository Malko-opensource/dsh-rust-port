#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isRuntimeArray(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(kind_in(value, 32))
}
