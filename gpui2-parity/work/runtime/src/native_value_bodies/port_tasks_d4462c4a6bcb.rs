#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_remainderState(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((text_is(value, &[97, 99, 116, 105, 118, 101])) || (text_is(value, &[98, 108, 111, 99, 107, 101, 100]))) { borrowed(value) } else { Projection::Text(&[112, 101, 110, 100, 105, 110, 103]) })
}
