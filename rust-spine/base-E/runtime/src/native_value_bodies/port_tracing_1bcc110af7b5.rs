#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_eventSources(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok({ let left = required_field(value, "sourceEventSeqs", &[115, 111, 117, 114, 99, 101, 69, 118, 101, 110, 116, 83, 101, 113, 115])?; if kind_in(left, 3) { Projection::Array(vec![]) } else { borrowed(left) } })
}
