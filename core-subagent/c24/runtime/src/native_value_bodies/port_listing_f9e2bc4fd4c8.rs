#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_fieldsOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))) { borrowed(value) } else { Projection::Undefined })
}

pub fn f_capacity(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if kind_in(value, 1) { return Ok(Projection::Undefined); }
    Ok(if ((kind_in(value, 8) && value.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) && ((value.and_then(JsonRef::number).expect("numeric guard")) > (0f64))) { borrowed(value) } else { Projection::Bool(false) })
}
