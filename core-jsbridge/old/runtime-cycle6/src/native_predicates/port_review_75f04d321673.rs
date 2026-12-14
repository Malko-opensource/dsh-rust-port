#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isFilePosition(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((text_is(value, &[116, 101, 120, 116])) || (text_is(value, &[102, 105, 108, 101]))))
}
