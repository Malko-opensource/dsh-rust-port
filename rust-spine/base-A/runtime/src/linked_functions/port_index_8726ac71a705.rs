#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_2593<'a>(p_executable: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("product", super::LinkedProjection::Value(super::LinkedValue::Text(vec![87, 101, 67, 111, 109]))), ("program", super::LinkedProjection::Value(super::LinkedValue::Text((crate::scalar_declarations::port_directory_8424a2b97411::C_PROGRAM).to_vec()))), ("executable", super::LinkedProjection::Input(p_executable)), ("scripts", super::LinkedProjection::Value(super::LinkedValue::Boolean(true)))]))
}

