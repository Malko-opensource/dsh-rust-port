#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_encodingOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if (kind_in(value, 1) || kind_in(value, 2)) { return Ok(Projection::Undefined); }
    if kind_in(value, 16) { return Ok(borrowed(value)); }
    Ok({ let left = field(value, "encoding", &[101, 110, 99, 111, 100, 105, 110, 103]); if kind_in(left, 3) { Projection::Undefined } else { borrowed(left) } })
}

pub fn f_streamAutoDestroy(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok({ let left = value; if kind_in(left, 3) { Projection::Bool(true) } else { borrowed(left) } })
}
