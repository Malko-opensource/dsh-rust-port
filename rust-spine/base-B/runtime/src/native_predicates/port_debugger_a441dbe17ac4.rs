#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isStringArray(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(value, 32) && every(value, |item_0| Ok(kind_in(Some(item_0), 16)))?))
}
