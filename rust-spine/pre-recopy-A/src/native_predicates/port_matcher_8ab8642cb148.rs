#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isMatchAll(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 1) || (text_is(value, &[]))) || (text_is(value, &[42]))))
}
