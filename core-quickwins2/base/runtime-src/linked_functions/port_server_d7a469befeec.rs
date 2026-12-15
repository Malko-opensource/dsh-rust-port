#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_19329<'a>(p_params: Option<JsonRef<'a>>) -> Result<Option<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_params, "contentBlocks", &[99, 111, 110, 116, 101, 110, 116, 66, 108, 111, 99, 107, 115])?, "find", "params.contentBlocks.find")?;
    for item in iterator { if f_linked_callable_at_19355(Some(item))? { return Ok(Some(item)); } }
    Ok(None)
}

pub(crate) fn f_linked_callable_at_19355(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116])))
}

pub(crate) fn f_linked_array_at_29662<'a>(p_teardownResults: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_teardownResults, "filter", "teardownResults.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_29692(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_29692(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "status", &[115, 116, 97, 116, 117, 115])?, &[114, 101, 106, 101, 99, 116, 101, 100])))
}

pub(crate) fn f_linked_callable_at_30932(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!((text_is(value, &[115, 101, 115, 115, 105, 111, 110, 73, 100]))) && !((text_is(value, &[99, 111, 110, 116, 101, 110, 116, 66, 108, 111, 99, 107, 115])))) && !((text_is(value, &[116, 105, 109, 101, 90, 111, 110, 101])))))
}

pub(crate) fn f_linked_callable_at_31819(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!((text_is(value, &[115, 101, 115, 115, 105, 111, 110, 73, 100]))) && !((text_is(value, &[112, 101, 114, 109, 105, 115, 115, 105, 111, 110, 77, 111, 100, 101])))))
}

