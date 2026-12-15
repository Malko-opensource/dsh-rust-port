#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_expression_at_7213(p_address: &[u16]) -> bool {
    return (!(p_address).starts_with(crate::scalar_declarations::port_changes_1247342155fa::C_CHANGES_REVIEW_ADDRESS));
}

pub(crate) fn f_linked_expression_at_7291(p_address: &[u16]) -> Vec<u16> {
    return crate::scalar_ops::slice(p_address, ((crate::scalar_declarations::port_changes_1247342155fa::C_CHANGES_REVIEW_ADDRESS).len() as f64), None).to_vec();
}

pub(crate) fn f_linked_callable_at_3804(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((value.and_then(JsonRef::number).is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0) && ((value.and_then(JsonRef::number).expect("numeric guard")) >= (0f64))))
}

