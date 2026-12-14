#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isSyntaxError(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && (text_is(field(value, "name", &[110, 97, 109, 101]), &[83, 121, 110, 116, 97, 120, 69, 114, 114, 111, 114]))))
}
