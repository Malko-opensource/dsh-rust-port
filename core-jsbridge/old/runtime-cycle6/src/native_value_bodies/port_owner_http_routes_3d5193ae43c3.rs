#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_ownerLoginFailureCode(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((text_is(value, &[114, 101, 108, 97, 121, 45, 99, 104, 97, 110, 103, 101, 100])) || (text_is(value, &[105, 110, 115, 116, 97, 110, 99, 101, 45, 99, 104, 97, 110, 103, 101, 100]))) { return Ok(Projection::Text(&[111, 119, 110, 101, 114, 45, 108, 111, 103, 105, 110, 45, 109, 105, 115, 109, 97, 116, 99, 104])); }
    Ok(Projection::Text(&[111, 119, 110, 101, 114, 45, 108, 111, 103, 105, 110, 45, 101, 120, 112, 105, 114, 101, 100]))
}
