#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!(kind_in(value, 2)) && kind_in(value, 98)) && !(kind_in(value, 32))))
}

pub fn f_isBrowserPrompt(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[117, 115, 101, 114])) && kind_in(required_field(value, "rpcId", &[114, 112, 99, 73, 100])?, 16)))
}

pub fn f_isProjectInstruction(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[97, 103, 101, 110, 116, 45, 105, 110, 115, 116, 114, 117, 99, 116, 105, 111, 110, 115])))
}

pub fn f_isCheckpoint(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    let slot_0 = required_field(value, "kind", &[107, 105, 110, 100])?;
    Ok((text_is(slot_0, &[99, 111, 109, 112, 97, 99, 116, 45, 99, 104, 101, 99, 107, 112, 111, 105, 110, 116])))
}
