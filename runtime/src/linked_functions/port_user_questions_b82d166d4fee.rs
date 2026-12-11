#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_3709<'a>(p_answer: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_answer, "selected", &[115, 101, 108, 101, 99, 116, 101, 100])?, "every", "answer.selected.every")?;
    for item in iterator { if !f_linked_callable_at_3731(Some(item))? { return Ok(false); } }
    Ok(true)
}

pub(crate) fn f_linked_callable_at_3731(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(kind_in(value, 16))
}

