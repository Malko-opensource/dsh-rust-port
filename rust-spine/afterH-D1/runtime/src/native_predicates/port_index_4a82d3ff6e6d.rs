#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isTerminal(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((text_is(value, &[99, 111, 109, 112, 108, 101, 116, 101, 100])) || (text_is(value, &[107, 105, 108, 108, 101, 100]))) || (text_is(value, &[102, 97, 105, 108, 101, 100]))))
}
