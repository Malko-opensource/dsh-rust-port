#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isPlugin(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if kind_in(value, 0) { return Ok(true); }
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && kind_in(field(value, "apply", &[97, 112, 112, 108, 121]), 0)))
}
