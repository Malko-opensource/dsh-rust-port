#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_presentSessionSearchCall(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("card", Projection::Text(&[103, 101, 110, 101, 114, 105, 99])), ("kind", Projection::Text(&[115, 101, 97, 114, 99, 104])), ("title", Projection::Text(&[83, 101, 97, 114, 99, 104, 32, 112, 114, 105, 111, 114, 32, 115, 101, 115, 115, 105, 111, 110, 115])), ("rawInput", borrowed(required_field(value, "query", &[113, 117, 101, 114, 121])?))]))
}

pub fn f_presentEventSearchCall(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("card", Projection::Text(&[103, 101, 110, 101, 114, 105, 99])), ("kind", Projection::Text(&[115, 101, 97, 114, 99, 104])), ("title", Projection::Text(&[83, 101, 97, 114, 99, 104, 32, 115, 101, 115, 115, 105, 111, 110, 32, 101, 118, 101, 110, 116, 115])), ("rawInput", borrowed(required_field(value, "query", &[113, 117, 101, 114, 121])?))]))
}
