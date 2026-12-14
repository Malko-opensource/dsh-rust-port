#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_kindRank(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(value, &[100, 105, 114, 101, 99, 116, 111, 114, 121])) { Projection::Number(0f64) } else { Projection::Number(1f64) })
}
