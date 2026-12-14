#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isMode(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((((text_is(value, &[101, 109, 105, 116])) || (text_is(value, &[98, 97, 105, 108]))) || (text_is(value, &[119, 97, 116, 101, 114, 102, 97, 108, 108]))) || (text_is(value, &[112, 97, 114, 97, 108, 108, 101, 108]))) || (text_is(value, &[115, 101, 114, 105, 97, 108]))))
}
