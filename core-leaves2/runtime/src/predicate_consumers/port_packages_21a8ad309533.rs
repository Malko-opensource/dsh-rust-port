#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_isBundle(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    let slot_0 = field(field(value, "dsh", &[100, 115, 104]), "bundle", &[98, 117, 110, 100, 108, 101]);
    if !(crate::native_predicates::port_packages_21a8ad309533::f_isObject(slot_0)?) { return Ok(false); }
    Ok((kind_in(field(slot_0, "patch", &[112, 97, 116, 99, 104]), 16) || (kind_in(field(slot_0, "patch", &[112, 97, 116, 99, 104]), 32) && every(field(slot_0, "patch", &[112, 97, 116, 99, 104]), |item_1| Ok(kind_in(Some(item_1), 16)))?)))
}
