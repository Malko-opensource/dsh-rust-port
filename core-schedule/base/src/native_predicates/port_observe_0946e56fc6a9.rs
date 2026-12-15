#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isTerminal(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!((text_is(value, &[114, 117, 110, 110, 105, 110, 103]))) && !((text_is(value, &[115, 116, 111, 112, 112, 105, 110, 103])))))
}
