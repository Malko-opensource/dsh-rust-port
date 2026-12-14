#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_11944(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!((text_is(required_field(value, "folded", &[102, 111, 108, 100, 101, 100])?, &[]))))
}

