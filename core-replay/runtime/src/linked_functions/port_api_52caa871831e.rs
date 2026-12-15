#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_9574(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 117, 114, 110, 47, 101, 110, 100])))
}

pub(crate) fn f_linked_array_at_17096<'a>(p_event: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(crate::native_predicates::required_field(crate::native_predicates::required_field(p_event, "data", &[100, 97, 116, 97])?, "message", &[109, 101, 115, 115, 97, 103, 101])?, "content", &[99, 111, 110, 116, 101, 110, 116])?, "filter", "event.data.message.content.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_17137(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_17137(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116])))
}

