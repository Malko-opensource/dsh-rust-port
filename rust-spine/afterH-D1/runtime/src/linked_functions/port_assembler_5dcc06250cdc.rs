#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_5137<'a>(p_all: Option<JsonRef<'a>>) -> Result<Vec<bool>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_all, "map", "all.map")?;
    let mut result = Vec::new();
    for item in iterator { result.push(f_linked_callable_at_5145(Some(item))?); }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_5145(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 111, 111, 108, 45, 99, 97, 108, 108]))))
}

