#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_1246<'a>(p_parameters: Option<JsonRef<'a>>) -> Result<Option<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_parameters, "find", "parameters.find")?;
    for item in iterator { if f_linked_callable_at_1262(Some(item))? { return Ok(Some(item)); } }
    Ok(None)
}

pub(crate) fn f_linked_callable_at_1262(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((text_is(required_field(value, "name", &[110, 97, 109, 101])?, &[115, 101, 115, 115, 105, 111, 110, 73, 100])) || (text_is(required_field(value, "wire", &[119, 105, 114, 101])?, &[115, 101, 115, 115, 105, 111, 110, 73, 100]))))
}

