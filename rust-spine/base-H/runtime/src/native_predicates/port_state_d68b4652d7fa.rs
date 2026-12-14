#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isAgentInstructionsSource(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((((kind_in(value, 98) && !(kind_in(value, 2))) && field(value, "kind", &[107, 105, 110, 100]).is_some()) && (text_is(field(value, "kind", &[107, 105, 110, 100]), &[97, 103, 101, 110, 116, 45, 105, 110, 115, 116, 114, 117, 99, 116, 105, 111, 110, 115]))) && field(value, "changes", &[99, 104, 97, 110, 103, 101, 115]).is_some()) && kind_in(field(value, "changes", &[99, 104, 97, 110, 103, 101, 115]), 32)))
}

pub fn f_isRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))))
}
