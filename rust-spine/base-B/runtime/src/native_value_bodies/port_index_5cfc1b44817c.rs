#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_settled(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("status", Projection::Text(&[115, 101, 116, 116, 108, 101, 100])), ("decision", borrowed(value))]))
}

pub fn f_refused(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("status", Projection::Text(&[114, 101, 102, 117, 115, 101, 100])), ("reason", borrowed(value))]))
}
