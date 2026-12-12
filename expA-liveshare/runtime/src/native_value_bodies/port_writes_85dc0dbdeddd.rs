#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_refusal(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("ok", Projection::Bool(false)), ("code", if (text_is(required_field(value, "code", &[99, 111, 100, 101])?, &[117, 110, 97, 117, 116, 104, 101, 110, 116, 105, 99, 97, 116, 101, 100])) { Projection::Text(&[102, 97, 105, 108, 101, 100]) } else { borrowed(required_field(value, "code", &[99, 111, 100, 101])?) }), ("message", borrowed(required_field(value, "message", &[109, 101, 115, 115, 97, 103, 101])?))]))
}
