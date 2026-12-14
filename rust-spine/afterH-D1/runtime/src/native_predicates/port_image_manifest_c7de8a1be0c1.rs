#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isCount(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 8) && value.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && ((value.and_then(JsonRef::number).expect("numeric guard")) >= (0f64))))
}
