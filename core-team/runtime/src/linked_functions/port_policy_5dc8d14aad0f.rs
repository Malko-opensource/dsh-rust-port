#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_8242<'a>(p_fallbacks: Option<JsonRef<'a>>) -> Result<Option<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_fallbacks, "find", "fallbacks.find")?;
    for item in iterator { if f_linked_callable_at_8257(Some(item))? { return Ok(Some(item)); } }
    Ok(None)
}

pub(crate) fn f_linked_callable_at_8257(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 1)))
}

pub(crate) fn f_linked_callable_at_8723(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(value, &[]))))
}

