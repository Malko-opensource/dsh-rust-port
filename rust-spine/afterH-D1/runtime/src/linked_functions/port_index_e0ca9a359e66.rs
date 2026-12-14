#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_11483<'a>(p_parts: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_parts, "every", "parts.every")?;
    for item in iterator { if !f_linked_callable_at_11495(Some(item))? { return Ok(false); } }
    Ok(true)
}

pub(crate) fn f_linked_callable_at_11495(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((value.and_then(JsonRef::number) == Some(0f64)))
}

