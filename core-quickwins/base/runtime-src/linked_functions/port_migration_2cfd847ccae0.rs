#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_4743<'a>(p_cleanup: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_cleanup, "filter", "cleanup.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_4758(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_4758(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "status", &[115, 116, 97, 116, 117, 115])?, &[114, 101, 106, 101, 99, 116, 101, 100])))
}

