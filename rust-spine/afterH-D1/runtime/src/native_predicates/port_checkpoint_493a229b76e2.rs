#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isCompactCheckpointSource(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[99, 111, 109, 112, 97, 99, 116, 45, 99, 104, 101, 99, 107, 112, 111, 105, 110, 116])))
}
