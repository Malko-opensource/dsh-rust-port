#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_54557<'a>(p_results: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_results, "filter", "results.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_54583(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_54583(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "status", &[115, 116, 97, 116, 117, 115])?, &[114, 101, 106, 101, 99, 116, 101, 100])))
}

pub(crate) fn f_linked_array_at_72740<'a>(p_results: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_results, "filter", "results.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_72755(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_72755(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "status", &[115, 116, 97, 116, 117, 115])?, &[114, 101, 106, 101, 99, 116, 101, 100])))
}

pub(crate) fn f_linked_array_at_73456<'a>(p_results: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_results, "filter", "results.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_73471(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_73471(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "status", &[115, 116, 97, 116, 117, 115])?, &[114, 101, 106, 101, 99, 116, 101, 100])))
}

