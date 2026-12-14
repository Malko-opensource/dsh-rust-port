#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_supportsCapability(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if kind_in(value, 1) { return Ok(Projection::Bool(false)); }
    if kind_in(value, 4) { return Ok(borrowed(value)); }
    Ok(Projection::Bool(true))
}

pub fn f_toRange(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("start", Projection::Object(vec![("line", borrowed(required_field(required_field(value, "start", &[115, 116, 97, 114, 116])?, "line", &[108, 105, 110, 101])?)), ("character", borrowed(required_field(required_field(value, "start", &[115, 116, 97, 114, 116])?, "character", &[99, 104, 97, 114, 97, 99, 116, 101, 114])?))])), ("end", Projection::Object(vec![("line", borrowed(required_field(required_field(value, "end", &[101, 110, 100])?, "line", &[108, 105, 110, 101])?)), ("character", borrowed(required_field(required_field(value, "end", &[101, 110, 100])?, "character", &[99, 104, 97, 114, 97, 99, 116, 101, 114])?))]))]))
}
