#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_19588<'a>(p_tools: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_tools, "every", "tools.every")?;
    for item in iterator { if !f_linked_callable_at_19600(Some(item))? { return Ok(false); } }
    Ok(true)
}

pub(crate) fn f_linked_callable_at_19600(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((required_field(value, "deferLoading", &[100, 101, 102, 101, 114, 76, 111, 97, 100, 105, 110, 103])?.and_then(JsonRef::boolean) == Some(true)))
}

pub(crate) fn f_linked_array_at_19718<'a>(p_message: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "message.content.some")?;
    for item in iterator { if f_linked_callable_at_19739(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_19739(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 97, 100, 100, 105, 116, 105, 111, 110])) || (text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 114, 101, 109, 111, 118, 97, 108]))))
}


pub(crate) fn f_linked_array_caller_at_20539<'a>(p_message: Option<crate::wire_json::JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    crate::linked_functions::port_content_59512f341a98::f_contentHasImage(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?)
}
