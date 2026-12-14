#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isThenable(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (kind_in(value, 2) || (!(kind_in(value, 98)) && !(kind_in(value, 0)))) { return Ok(false); }
    Ok(kind_in(field(value, "then", &[116, 104, 101, 110]), 0))
}
