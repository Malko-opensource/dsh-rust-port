#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_3097<'a>(p_events: Option<JsonRef<'a>>) -> Result<Option<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_events, "findLast", "events.findLast")?;
    for item in iterator.rev() { if f_linked_callable_at_3113(Some(item))? { return Ok(Some(item)); } }
    Ok(None)
}

pub(crate) fn f_linked_callable_at_3113(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 117, 114, 110, 47, 101, 110, 100])))
}

pub(crate) fn f_linked_array_at_15411<'a>(p_inbox: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_inbox, "nextStep", &[110, 101, 120, 116, 83, 116, 101, 112])?, "some", "inbox.nextStep.some")?;
    for item in iterator { if f_linked_callable_at_15431(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_15431(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(required_field(value, "source", &[115, 111, 117, 114, 99, 101])?, "kind", &[107, 105, 110, 100])?, &[117, 115, 101, 114])))
}

pub(crate) fn f_linked_array_at_16288<'a>(p_admission: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_admission, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "admission.content.some")?;
    for item in iterator { if f_linked_callable_at_16311(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_16311(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[105, 109, 97, 103, 101])))
}

pub(crate) fn f_linked_array_at_21544<'a>(p_request: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(crate::native_predicates::required_field(p_request, "action", &[97, 99, 116, 105, 111, 110])?, "content", &[99, 111, 110, 116, 101, 110, 116])?, "some", "request.action.content.some")?;
    for item in iterator { if f_linked_callable_at_21572(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_21572(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116]))))
}

