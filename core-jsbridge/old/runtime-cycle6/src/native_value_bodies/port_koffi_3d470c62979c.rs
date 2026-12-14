#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_describe(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if kind_in(value, 16) { borrowed(value) } else { { let left = field(value, "__dshKoffiType", &[95, 95, 100, 115, 104, 75, 111, 102, 102, 105, 84, 121, 112, 101]); if kind_in(left, 3) { Projection::Text(&[97, 110, 111, 110, 121, 109, 111, 117, 115]) } else { borrowed(left) } } })
}
