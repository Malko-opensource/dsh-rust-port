#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_shareViewerOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[115, 104, 97, 114, 101, 45, 118, 105, 101, 119, 101, 114])) { borrowed(value) } else { Projection::Undefined })
}
