#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isWebSource(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if ((!(kind_in(value, 98)) || kind_in(value, 2)) || kind_in(value, 32)) { return Ok(false); }
    let slot_0 = field(value, "url", &[117, 114, 108]);
    let slot_1 = field(value, "title", &[116, 105, 116, 108, 101]);
    let slot_2 = field(value, "snippet", &[115, 110, 105, 112, 112, 101, 116]);
    let slot_3 = field(value, "publishedAt", &[112, 117, 98, 108, 105, 115, 104, 101, 100, 65, 116]);
    Ok((((kind_in(slot_0, 16) && (kind_in(slot_1, 1) || kind_in(slot_1, 16))) && (kind_in(slot_2, 1) || kind_in(slot_2, 16))) && (kind_in(slot_3, 1) || kind_in(slot_3, 16))))
}
