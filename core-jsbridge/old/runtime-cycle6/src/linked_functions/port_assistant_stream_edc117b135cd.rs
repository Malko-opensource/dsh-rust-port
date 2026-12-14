#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_11829(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(value, &[]))))
}

pub(crate) fn f_linked_array_at_20324<'a>(p_record: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_record, "dt", &[100, 116])?, "some", "record.dt.some")?;
    for item in iterator { if f_linked_callable_at_20339(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_20339(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(value.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)))
}

pub(crate) fn f_linked_array_at_20882<'a>(p_value: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_value, "some", "value.some")?;
    for item in iterator { if f_linked_callable_at_20893(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_20893(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 16)))
}

