#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_2312<'a>(p_events: Option<JsonRef<'a>>) -> Result<Option<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_events, "findLast", "events.findLast")?;
    for item in iterator.rev() { if f_linked_callable_at_2328(Some(item))? { return Ok(Some(item)); } }
    Ok(None)
}

pub(crate) fn f_linked_callable_at_2328(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[115, 101, 115, 115, 105, 111, 110, 47, 116, 105, 116, 108, 101])))
}

pub(crate) fn f_linked_array_at_4547<'a>(p_message: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "message.content.some")?;
    for item in iterator { if f_linked_callable_at_4568(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_4568(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 99, 97, 108, 108])))
}

