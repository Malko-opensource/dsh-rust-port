#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_isBinary(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[102, 105, 108, 101])) { borrowed(required_field(value, "binary", &[98, 105, 110, 97, 114, 121])?) } else { Projection::Bool(false) })
}
