#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_statusOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(required_field(value, "state", &[115, 116, 97, 116, 101])?, &[114, 117, 110, 110, 105, 110, 103])) { Projection::Object(vec![("kind", Projection::Text(&[114, 117, 110, 110, 105, 110, 103]))]) } else { Projection::Object(vec![("kind", Projection::Text(&[101, 120, 105, 116, 101, 100])), ("exitCode", borrowed(required_field(value, "exitCode", &[101, 120, 105, 116, 67, 111, 100, 101])?)), ("signal", Projection::Null)]) })
}
