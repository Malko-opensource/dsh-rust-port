#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!(kind_in(value, 2)) && kind_in(value, 98)) && !(kind_in(value, 32))))
}

pub fn f_isStdioFdList(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(value, 32) && every(value, |item_0| Ok((((Some(item_0).and_then(JsonRef::number) == Some(0f64)) || (Some(item_0).and_then(JsonRef::number) == Some(1f64))) || (Some(item_0).and_then(JsonRef::number) == Some(2f64)))))?))
}
