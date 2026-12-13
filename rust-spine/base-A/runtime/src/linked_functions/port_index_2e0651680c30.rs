#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_26631<'a>(p_message: Option<crate::wire_json::JsonRef<'a>>, p_index: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_message,"seq",false)?), super::LinkedProjection::Input(p_index)]))
}

pub(crate) fn f_linked_array_at_10575<'a>(p_events: Option<JsonRef<'a>>) -> Result<Option<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_events, "findLast", "events.findLast")?;
    for item in iterator.rev() { if f_linked_callable_at_10591(Some(item))? { return Ok(Some(item)); } }
    Ok(None)
}

pub(crate) fn f_linked_callable_at_10591(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[115, 101, 115, 115, 105, 111, 110, 47, 116, 105, 116, 108, 101])))
}

