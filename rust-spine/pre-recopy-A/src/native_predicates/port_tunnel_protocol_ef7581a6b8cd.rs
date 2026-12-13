#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isShareRpcActor(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    if (!(kind_in(value, 98)) || kind_in(value, 2)) { return Ok(false); }
    let slot_0 = value;
    Ok((((((((kind_in(field(slot_0, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100]), 16) && !((text_is(field(slot_0, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100]), &[])))) && kind_in(field(slot_0, "tenantId", &[116, 101, 110, 97, 110, 116, 73, 100]), 16)) && !((text_is(field(slot_0, "tenantId", &[116, 101, 110, 97, 110, 116, 73, 100]), &[])))) && kind_in(field(slot_0, "subjectId", &[115, 117, 98, 106, 101, 99, 116, 73, 100]), 16)) && !((text_is(field(slot_0, "subjectId", &[115, 117, 98, 106, 101, 99, 116, 73, 100]), &[])))) && (kind_in(field(slot_0, "displayName", &[100, 105, 115, 112, 108, 97, 121, 78, 97, 109, 101]), 1) || (kind_in(field(slot_0, "displayName", &[100, 105, 115, 112, 108, 97, 121, 78, 97, 109, 101]), 16) && !((text_is(field(slot_0, "displayName", &[100, 105, 115, 112, 108, 97, 121, 78, 97, 109, 101]), &[])))))) && (kind_in(field(slot_0, "credential", &[99, 114, 101, 100, 101, 110, 116, 105, 97, 108]), 1) || kind_in(field(slot_0, "credential", &[99, 114, 101, 100, 101, 110, 116, 105, 97, 108]), 16))))
}

pub fn f_isSubjectIds(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(value, 32) && every(value, |item_0| Ok((kind_in(Some(item_0), 16) && !((text_is(Some(item_0), &[]))))))?))
}

pub fn f_isRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))))
}
