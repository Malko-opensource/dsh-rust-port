#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_5674<'a>(p_attributed: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_attributed, "every", "attributed.every")?;
    for item in iterator { if !f_linked_callable_at_5691(Some(item))? { return Ok(false); } }
    Ok(true)
}

pub(crate) fn f_linked_callable_at_5691(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 1)))
}

