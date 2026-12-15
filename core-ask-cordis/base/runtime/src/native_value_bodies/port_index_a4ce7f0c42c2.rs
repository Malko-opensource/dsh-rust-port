#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_stateOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if (text_is(required_field(required_field(value, "availability", &[97, 118, 97, 105, 108, 97, 98, 105, 108, 105, 116, 121])?, "phase", &[112, 104, 97, 115, 101])?, &[114, 101, 97, 100, 121])) { return Ok(Projection::Text(&[114, 101, 97, 100, 121])); }
    Ok(if (text_is(required_field(required_field(value, "availability", &[97, 118, 97, 105, 108, 97, 98, 105, 108, 105, 116, 121])?, "phase", &[112, 104, 97, 115, 101])?, &[117, 110, 97, 118, 97, 105, 108, 97, 98, 108, 101])) { Projection::Text(&[115, 105, 103, 110, 45, 105, 110, 45, 114, 101, 113, 117, 105, 114, 101, 100]) } else { Projection::Text(&[117, 110, 97, 118, 97, 105, 108, 97, 98, 108, 101]) })
}
