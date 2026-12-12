#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_defaultContext(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if kind_in(value, 1) { Projection::Undefined } else { Projection::Object(vec![("kind", Projection::Text(&[110, 117, 109, 101, 114, 105, 99])), ("id", borrowed(value))]) })
}
