#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_5086<'a>(p_route: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("path", super::LinkedProjection::Value(super::LinkedValue::Text((crate::scalar_declarations::port_protocol_7c0fddc66c66::C_UPLOAD_PATH).to_vec()))), ("methods", super::LinkedProjection::Array(vec![super::LinkedProjection::Value(super::LinkedValue::Text(vec![80, 79, 83, 84]))])), ("requestBody", super::LinkedProjection::Value(super::LinkedValue::Text(vec![115, 116, 114, 101, 97, 109, 105, 110, 103]))), ("fetch", super::LinkedProjection::Input(p_route))]))
}

