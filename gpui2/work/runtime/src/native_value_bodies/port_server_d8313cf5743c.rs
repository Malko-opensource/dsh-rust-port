#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_text(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("content", Projection::Array(vec![Projection::Object(vec![("type", Projection::Text(&[116, 101, 120, 116])), ("text", borrowed(value))])]))]))
}

pub fn f_failure(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("content", Projection::Array(vec![Projection::Object(vec![("type", Projection::Text(&[116, 101, 120, 116])), ("text", borrowed(value))])])), ("isError", Projection::Bool(true))]))
}
