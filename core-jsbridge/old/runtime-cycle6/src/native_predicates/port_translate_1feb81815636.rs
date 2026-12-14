#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isOpenCloseKind(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((value.and_then(JsonRef::number) == Some(1f64)) || (value.and_then(JsonRef::number) == Some(2f64))))
}

pub fn f_isProtocolCoordinate(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 8) && value.and_then(JsonRef::number).is_some_and(|n| n.is_finite() && n.fract() == 0.0)) && ((value.and_then(JsonRef::number).expect("numeric guard")) >= (0f64))))
}

pub fn f_isMarkedString(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if kind_in(value, 16) { return Ok(true); }
    if (kind_in(value, 2) || !(kind_in(value, 98))) { return Ok(false); }
    let slot_0 = value;
    Ok((kind_in(field(slot_0, "language", &[108, 97, 110, 103, 117, 97, 103, 101]), 16) && kind_in(field(slot_0, "value", &[118, 97, 108, 117, 101]), 16)))
}
