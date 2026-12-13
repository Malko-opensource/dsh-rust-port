#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_numericHttpStatus(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (((kind_in(value, 8) && value.and_then(JsonRef::number).is_some_and(|n| n.is_finite() && n.fract() == 0.0)) && ((value.and_then(JsonRef::number).expect("numeric guard")) >= (0f64))) && ((value.and_then(JsonRef::number).expect("numeric guard")) <= (65535f64))) { borrowed(value) } else { Projection::Undefined })
}
