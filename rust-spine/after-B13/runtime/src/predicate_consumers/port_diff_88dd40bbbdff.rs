#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_diffsFromMeta(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(Projection::Undefined); }
    let slot_0 = field(value, "diffs", &[100, 105, 102, 102, 115]);
    if ((!(kind_in(slot_0, 32)) || ((slot_0.and_then(JsonRef::items).expect("array guard").len() as f64) == (0f64))) || !(array_every(slot_0, crate::native_predicates::port_diff_88dd40bbbdff::f_isFileDiff)?)) { return Ok(Projection::Undefined); }
    Ok(Projection::borrow(slot_0))
}
