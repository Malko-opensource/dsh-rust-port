#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_normalizeInput(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if kind_in(value, 16) { Projection::Array(vec![Projection::Object(vec![("type", Projection::Text(&[116, 101, 120, 116])), ("text", borrowed(value))])]) } else { borrowed(value) })
}
