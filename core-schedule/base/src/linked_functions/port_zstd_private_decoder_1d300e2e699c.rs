#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_callable_at_1308(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(value, 0) && (text_is(field(value, "description", &[100, 101, 115, 99, 114, 105, 112, 116, 105, 111, 110]), &[107, 69, 114, 114, 111, 114]))))
}

