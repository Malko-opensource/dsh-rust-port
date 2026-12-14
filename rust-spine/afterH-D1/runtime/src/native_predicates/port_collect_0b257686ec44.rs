#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_objectLike(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(value, 2)) && (kind_in(value, 98) || kind_in(value, 0))))
}

pub fn f_record(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!(kind_in(value, 2)) && kind_in(value, 98)) && !(kind_in(value, 32))))
}
