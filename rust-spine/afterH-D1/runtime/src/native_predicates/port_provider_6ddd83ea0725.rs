#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isSavedComment(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((kind_in(value, 98) && !(kind_in(value, 2))) && field(value, "id", &[105, 100]).is_some()) && kind_in(field(value, "id", &[105, 100]), 8)))
}
