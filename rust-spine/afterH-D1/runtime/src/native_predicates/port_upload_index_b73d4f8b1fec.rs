#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_absent(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(field(value, "code", &[99, 111, 100, 101]), &[69, 78, 79, 69, 78, 84])))
}
