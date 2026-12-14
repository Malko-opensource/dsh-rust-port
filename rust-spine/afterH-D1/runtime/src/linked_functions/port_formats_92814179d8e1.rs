#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_array_at_5101<'a>(p_args: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_args, "pages", &[112, 97, 103, 101, 115])?, "some", "args.pages.some")?;
    for item in iterator { if f_linked_callable_at_5117(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_5117(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(value.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)) || ((value.and_then(JsonRef::number).expect("numeric guard")) < (1f64))))
}

