#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_hasApiSessionSubagentOwner(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(required_field(value, "header", &[104, 101, 97, 100, 101, 114])?, "origin", &[111, 114, 105, 103, 105, 110])?, &[115, 117, 98, 97, 103, 101, 110, 116])))
}
