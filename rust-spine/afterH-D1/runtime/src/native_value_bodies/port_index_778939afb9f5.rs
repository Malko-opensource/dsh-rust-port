#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_errorSchema(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("type", Projection::Text(&[111, 98, 106, 101, 99, 116])), ("additionalProperties", Projection::Bool(false)), ("properties", Projection::Object(vec![("code", Projection::Object(vec![("type", Projection::Text(&[115, 116, 114, 105, 110, 103])), ("required", Projection::Bool(true)), ("enum", borrowed(value))])), ("message", Projection::Object(vec![("type", Projection::Text(&[115, 116, 114, 105, 110, 103])), ("required", Projection::Bool(true))]))]))]))
}
