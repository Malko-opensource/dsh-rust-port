#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_expression_at_14977() -> super::LinkedValue {
    return super::LinkedValue::Object(vec![("maxPixels", super::LinkedValue::Number(crate::scalar_declarations::port_config_012904a447a2::C_DEFAULT_REQUEST_IMAGE_PIXEL_BUDGET)), ("maxImageBytes", super::LinkedValue::Number(crate::scalar_declarations::port_config_012904a447a2::C_DEFAULT_REQUEST_IMAGE_MAX_BYTES))]);
}

pub(crate) fn f_linked_array_at_2393<'a>(p_message: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "message.content.some")?;
    for item in iterator { if f_linked_callable_at_2414(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_2414(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 97, 100, 100, 105, 116, 105, 111, 110])) || (text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 114, 101, 109, 111, 118, 97, 108]))))
}

pub(crate) fn f_linked_array_at_2880<'a>(p_message: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "message.content.some")?;
    for item in iterator { if f_linked_callable_at_2901(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_2901(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116]))))
}


pub(crate) fn f_linked_array_caller_at_2652<'a>(p_message: Option<crate::wire_json::JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    crate::linked_functions::port_content_59512f341a98::f_contentHasImage(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?)
}

pub(crate) fn f_linked_array_caller_at_9030<'a>(p_message: Option<crate::wire_json::JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    crate::linked_functions::port_content_59512f341a98::f_contentHasImage(crate::native_predicates::required_field(p_message, "content", &[99, 111, 110, 116, 101, 110, 116])?)
}
