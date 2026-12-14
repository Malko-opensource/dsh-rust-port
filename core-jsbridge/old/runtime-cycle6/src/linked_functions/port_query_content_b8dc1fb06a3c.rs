#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_1200(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!((text_is(value, &[116, 121, 112, 101]))) && !((text_is(value, &[116, 101, 120, 116])))))
}

pub(crate) fn f_linked_callable_at_1773(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((!((text_is(value, &[116, 121, 112, 101]))) && !((text_is(value, &[100, 97, 116, 97])))) && !((text_is(value, &[109, 105, 109, 101, 84, 121, 112, 101])))) && !((text_is(value, &[110, 97, 109, 101])))))
}

