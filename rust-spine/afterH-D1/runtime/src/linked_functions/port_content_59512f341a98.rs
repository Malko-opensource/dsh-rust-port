#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_13719<'a>(p_tool: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_tool,"name",false)?), super::LinkedProjection::Input(p_tool)]))
}

pub(crate) fn f_linked_callable_at_14357<'a>(p_tool: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_tool,"name",false)?), super::LinkedProjection::Input(p_tool)]))
}

pub(crate) fn f_linked_callable_at_14551<'a>(p_tool: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_tool,"name",false)?), super::LinkedProjection::Input(p_tool)]))
}

pub fn f_contentHasImage<'a>(p_content: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_content, "some", "content.some")?;
    for item in iterator { if f_linked_callable_at_5702(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_5702(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[105, 109, 97, 103, 101])))
}

pub(crate) fn f_linked_array_at_13468<'a>(p_messages: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_messages, "filter", "messages.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_13484(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_13484(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "role", &[114, 111, 108, 101])?, &[100, 101, 118, 101, 108, 111, 112, 101, 114]))))
}

pub(crate) fn f_linked_callable_at_16702(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((required_field(value, "deferLoading", &[100, 101, 102, 101, 114, 76, 111, 97, 100, 105, 110, 103])?.and_then(JsonRef::boolean) == Some(true)))
}


pub(crate) fn f_linked_array_caller_at_12708<'a>(p_message: Option<crate::wire_json::JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    crate::linked_functions::port_content_59512f341a98::f_contentHasImage(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?)
}
