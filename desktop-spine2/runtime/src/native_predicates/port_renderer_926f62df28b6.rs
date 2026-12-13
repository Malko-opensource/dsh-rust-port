#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_needsArrayParentheses(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((((text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[117, 110, 105, 111, 110])) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[105, 110, 116, 101, 114, 115, 101, 99, 116, 105, 111, 110]))) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[102, 117, 110, 99, 116, 105, 111, 110]))) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[99, 111, 110, 115, 116, 114, 117, 99, 116, 111, 114]))) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[99, 111, 110, 100, 105, 116, 105, 111, 110, 97, 108]))))
}
