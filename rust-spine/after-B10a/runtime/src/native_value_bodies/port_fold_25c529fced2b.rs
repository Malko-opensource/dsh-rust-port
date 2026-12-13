#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_goalChangeRef(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(required_field(value, "operation", &[111, 112, 101, 114, 97, 116, 105, 111, 110])?, &[99, 108, 101, 97, 114])) { borrowed(required_field(value, "cleared", &[99, 108, 101, 97, 114, 101, 100])?) } else { Projection::Object(vec![("id", borrowed(required_field(required_field(value, "goal", &[103, 111, 97, 108])?, "id", &[105, 100])?)), ("revision", borrowed(required_field(required_field(value, "goal", &[103, 111, 97, 108])?, "revision", &[114, 101, 118, 105, 115, 105, 111, 110])?))]) })
}
