#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isRunning(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!((text_is(value, &[97, 117, 116, 104, 111, 114, 105, 122, 101, 100]))) && !((text_is(value, &[99, 97, 110, 99, 101, 108, 108, 101, 100])))) && !((text_is(value, &[102, 97, 105, 108, 101, 100])))))
}
