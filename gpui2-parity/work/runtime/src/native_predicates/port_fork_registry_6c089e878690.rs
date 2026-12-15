#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isForkCreator(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (!(kind_in(value, 98)) || kind_in(value, 2)) { return Ok(false); }
    let slot_0 = value;
    Ok(((((kind_in(field(slot_0, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100]), 16) && !((text_is(field(slot_0, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100]), &[])))) && kind_in(field(slot_0, "tenantId", &[116, 101, 110, 97, 110, 116, 73, 100]), 16)) && kind_in(field(slot_0, "subjectId", &[115, 117, 98, 106, 101, 99, 116, 73, 100]), 16)) && !((text_is(field(slot_0, "subjectId", &[115, 117, 98, 106, 101, 99, 116, 73, 100]), &[])))))
}
