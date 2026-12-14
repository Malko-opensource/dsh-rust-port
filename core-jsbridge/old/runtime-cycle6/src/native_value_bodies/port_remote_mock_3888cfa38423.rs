#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_ok(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("ok", Projection::Bool(true)), ("value", borrowed(value))]))
}
