#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_activationAgent(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[108, 111, 99, 97, 108])) { borrowed(required_field(required_field(value, "handle", &[104, 97, 110, 100, 108, 101])?, "agent", &[97, 103, 101, 110, 116])?) } else { Projection::Undefined })
}
