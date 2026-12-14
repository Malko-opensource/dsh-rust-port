#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_repositoryOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("forge", Projection::Text(&[103, 105, 116, 108, 97, 98])), ("host", borrowed(required_field(value, "host", &[104, 111, 115, 116])?)), ("owner", borrowed(required_field(value, "owner", &[111, 119, 110, 101, 114])?)), ("name", borrowed(required_field(value, "name", &[110, 97, 109, 101])?))]))
}
