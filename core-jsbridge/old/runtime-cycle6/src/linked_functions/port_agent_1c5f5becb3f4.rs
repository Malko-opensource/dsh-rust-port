#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_15941<'a>(p_observed: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_observed, "events", &[101, 118, 101, 110, 116, 115])?, "some", "observed.events.some")?;
    for item in iterator { if f_linked_callable_at_15962(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_15962(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 117, 114, 110, 47, 115, 116, 97, 114, 116])))
}

