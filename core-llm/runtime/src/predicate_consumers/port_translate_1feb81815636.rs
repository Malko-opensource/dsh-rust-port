#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_supportsTransientOpen(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if kind_in(value, 1) { return Ok(false); }
    if kind_in(value, 8) { return Ok(crate::native_predicates::port_translate_1feb81815636::f_isOpenCloseKind(value)?); }
    Ok((required_field(value, "openClose", &[111, 112, 101, 110, 67, 108, 111, 115, 101])?.and_then(JsonRef::boolean) == Some(true)))
}

pub fn f_isPosition(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (kind_in(value, 2) || !(kind_in(value, 98))) { return Ok(false); }
    let slot_0 = value;
    Ok((crate::native_predicates::port_translate_1feb81815636::f_isProtocolCoordinate(field(slot_0, "line", &[108, 105, 110, 101]))? && crate::native_predicates::port_translate_1feb81815636::f_isProtocolCoordinate(field(slot_0, "character", &[99, 104, 97, 114, 97, 99, 116, 101, 114]))?))
}

pub fn f_isRange(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (kind_in(value, 2) || !(kind_in(value, 98))) { return Ok(false); }
    let slot_0 = value;
    Ok((crate::predicate_consumers::port_translate_1feb81815636::f_isPosition(field(slot_0, "start", &[115, 116, 97, 114, 116]))? && crate::predicate_consumers::port_translate_1feb81815636::f_isPosition(field(slot_0, "end", &[101, 110, 100]))?))
}

pub fn f_isLocationLink(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(required_field(value, "targetUri", &[116, 97, 114, 103, 101, 116, 85, 114, 105])?, 16) && crate::predicate_consumers::port_translate_1feb81815636::f_isRange(required_field(value, "targetSelectionRange", &[116, 97, 114, 103, 101, 116, 83, 101, 108, 101, 99, 116, 105, 111, 110, 82, 97, 110, 103, 101])?)?))
}

pub fn f_isLocation(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(required_field(value, "uri", &[117, 114, 105])?, 16) && crate::predicate_consumers::port_translate_1feb81815636::f_isRange(required_field(value, "range", &[114, 97, 110, 103, 101])?)?))
}
