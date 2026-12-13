#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_4747<'a>(p_receipts: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_receipts, "some", "receipts.some")?;
    for item in iterator { if f_linked_callable_at_4761(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_4761(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(value, 1)) && kind_in(required_field(value, "targetSessionId", &[116, 97, 114, 103, 101, 116, 83, 101, 115, 115, 105, 111, 110, 73, 100])?, 1)))
}

