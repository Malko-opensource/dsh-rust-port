#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_3334(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(value, 1)) && !(kind_in(required_field(value, "uid", &[117, 105, 100])?, 2))))
}

