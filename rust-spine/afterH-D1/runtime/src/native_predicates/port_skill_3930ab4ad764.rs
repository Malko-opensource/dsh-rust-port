#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_usable(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!((text_is(required_field(value, "availability", &[97, 118, 97, 105, 108, 97, 98, 105, 108, 105, 116, 121])?, &[109, 105, 115, 115, 105, 110, 103]))) && kind_in(required_field(value, "readOnlyReason", &[114, 101, 97, 100, 79, 110, 108, 121, 82, 101, 97, 115, 111, 110])?, 1)) && kind_in(required_field(value, "error", &[101, 114, 114, 111, 114])?, 1)))
}
