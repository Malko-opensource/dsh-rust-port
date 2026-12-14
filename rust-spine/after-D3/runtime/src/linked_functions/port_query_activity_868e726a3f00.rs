#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_2244<'a>(p_event: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(crate::native_predicates::required_field(p_event, "data", &[100, 97, 116, 97])?, "inserted", &[105, 110, 115, 101, 114, 116, 101, 100])?, "some", "event.data.inserted.some")?;
    for item in iterator { if f_linked_callable_at_2269(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_2269(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(required_field(value, "source", &[115, 111, 117, 114, 99, 101])?, "kind", &[107, 105, 110, 100])?, &[117, 115, 101, 114])))
}

