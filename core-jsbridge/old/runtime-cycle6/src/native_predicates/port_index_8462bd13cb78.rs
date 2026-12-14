#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isAgentInstructionsMessage(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(required_field(value, "source", &[115, 111, 117, 114, 99, 101])?, "kind", &[107, 105, 110, 100])?, &[97, 103, 101, 110, 116, 45, 105, 110, 115, 116, 114, 117, 99, 116, 105, 111, 110, 115])))
}
