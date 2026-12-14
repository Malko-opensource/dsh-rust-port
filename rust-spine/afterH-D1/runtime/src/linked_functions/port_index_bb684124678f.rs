#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

fn f_linked_import_4(a0: &[u16]) -> Vec<u16> { crate::scalar_functions::port_query_7514ffc7b652::f_quoteFtsData(a0) }

pub(crate) fn f_selectedDocumentsParams(p_query: &[u16], p_persistenceVisible: bool) -> Vec<super::LinkedPrimitive> {
    let v_expression = f_linked_import_4(p_query);
    let v_visible = (if p_persistenceVisible { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0x0000000000000000) });
    return vec![super::LinkedPrimitive::Text((crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_START).to_vec()), super::LinkedPrimitive::Text((crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_END).to_vec()), super::LinkedPrimitive::Text((v_expression.as_slice()).to_vec()), super::LinkedPrimitive::Number(v_visible), super::LinkedPrimitive::Number(v_visible), super::LinkedPrimitive::Text((crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_START).to_vec()), super::LinkedPrimitive::Text((crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_END).to_vec()), super::LinkedPrimitive::Text((v_expression.as_slice()).to_vec()), super::LinkedPrimitive::Text((crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_START).to_vec()), super::LinkedPrimitive::Number(crate::scalar_ops::utf8_byte_length(crate::scalar_functions::port_query_7514ffc7b652::C_FTS_HIGHLIGHT_START))];
}

pub(crate) fn f_linked_callable_at_14473<'a>(p_row: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_row,"id",false)?), super::LinkedProjection::Input(p_row)]))
}

pub(crate) fn f_linked_callable_at_14551<'a>(p_row: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_row,"id",false)?), super::LinkedProjection::Input(p_row)]))
}

pub(crate) fn f_linked_callable_at_14834(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(required_field(value, "loaded", &[108, 111, 97, 100, 101, 100])?, 1)))
}

