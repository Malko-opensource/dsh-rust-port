#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_2777<'a>(p_cli: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("product", super::LinkedProjection::Value(super::LinkedValue::Text(vec![70, 101, 105, 115, 104, 117]))), ("program", super::LinkedProjection::Value(super::LinkedValue::Text((crate::scalar_declarations::port_cli_b1a29c71f43e::C_PROGRAM).to_vec()))), ("executable", super::LinkedProjection::Input(super::linked_property(p_cli,"executable",false)?))]))
}

