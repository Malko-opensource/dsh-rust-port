#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_5957<'a>(p_message: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "message.content.some")?;
    for item in iterator { if f_linked_callable_at_5978(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_5978(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 97, 100, 100, 105, 116, 105, 111, 110])) || (text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 114, 101, 109, 111, 118, 97, 108]))))
}

pub(crate) fn f_linked_array_at_6182<'a>(p_message: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "message.content.some")?;
    for item in iterator { if f_linked_callable_at_6203(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_6203(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116]))))
}

pub(crate) fn f_linked_array_at_7602<'a>(p_message: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "filter", "message.content.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_7625(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_7625(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 95, 117, 115, 101])))
}

pub(crate) fn f_linked_array_at_7902<'a>(p_message: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "filter", "message.content.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_7925(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_7925(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 95, 114, 101, 115, 117, 108, 116])))
}

pub(crate) fn f_linked_array_at_8312<'a>(p_message: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "filter", "message.content.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_8335(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_8335(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 95, 114, 101, 115, 117, 108, 116]))))
}

