#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_2764<'a>(p_executable: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("product", super::LinkedProjection::Value(super::LinkedValue::Text(vec![84, 101, 110, 99, 101, 110, 116, 32, 77, 101, 101, 116, 105, 110, 103]))), ("program", super::LinkedProjection::Value(super::LinkedValue::Text((crate::scalar_declarations::port_directory_105892b349c3::C_PROGRAM).to_vec()))), ("executable", super::LinkedProjection::Input(p_executable))]))
}

