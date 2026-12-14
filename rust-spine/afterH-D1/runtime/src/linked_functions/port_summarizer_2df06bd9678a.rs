#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_9055<'a>(p_blocks: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_blocks, "filter", "blocks.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_9069(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_9069(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116])))
}


pub(crate) fn f_linked_array_caller_at_8919<'a>(p_blocks: Option<crate::wire_json::JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    crate::linked_functions::port_content_59512f341a98::f_contentHasImage(p_blocks)
}
