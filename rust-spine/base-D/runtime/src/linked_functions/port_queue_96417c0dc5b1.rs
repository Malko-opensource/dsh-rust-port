#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_7509(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "priority", &[112, 114, 105, 111, 114, 105, 116, 121])?, &[98, 97, 99, 107, 103, 114, 111, 117, 110, 100])))
}

pub(crate) fn f_linked_callable_at_9640(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "priority", &[112, 114, 105, 111, 114, 105, 116, 121])?, &[102, 111, 114, 101, 103, 114, 111, 117, 110, 100])))
}

pub(crate) fn f_linked_callable_at_10924(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "priority", &[112, 114, 105, 111, 114, 105, 116, 121])?, &[102, 111, 114, 101, 103, 114, 111, 117, 110, 100])))
}

