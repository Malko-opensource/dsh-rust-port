#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_signalOptions(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if kind_in(value, 1) { Projection::Undefined } else { Projection::Object(vec![("signal", borrowed(value))]) })
}
