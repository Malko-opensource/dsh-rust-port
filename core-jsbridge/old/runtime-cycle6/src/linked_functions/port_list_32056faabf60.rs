#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_7198<'a>(p_visible: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_visible, "filter", "visible.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_7222(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_7222(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(required_field(required_field(value, "header", &[104, 101, 97, 100, 101, 114])?, "cwd", &[99, 119, 100])?, 1)) && kind_in(required_field(required_field(value, "header", &[104, 101, 97, 100, 101, 114])?, "origin", &[111, 114, 105, 103, 105, 110])?, 1)))
}

