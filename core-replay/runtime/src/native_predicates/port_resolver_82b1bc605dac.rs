#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isMissingExecutable(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((kind_in(value, 98) && !(kind_in(value, 2))) && field(value, "code", &[99, 111, 100, 101]).is_some()) && (text_is(field(value, "code", &[99, 111, 100, 101]), &[69, 78, 79, 69, 78, 84]))))
}
