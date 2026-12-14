#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_isAborted(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(value, "aborted", &[97, 98, 111, 114, 116, 101, 100])?))
}
