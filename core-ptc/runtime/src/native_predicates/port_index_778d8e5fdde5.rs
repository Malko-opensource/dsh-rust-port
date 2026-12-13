#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_hasText(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(value, 1)) && !((text_is(value, &[])))))
}

pub fn f_hasRoundCap(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(value, 1)) && !((value.and_then(JsonRef::number) == Some(0f64)))))
}
