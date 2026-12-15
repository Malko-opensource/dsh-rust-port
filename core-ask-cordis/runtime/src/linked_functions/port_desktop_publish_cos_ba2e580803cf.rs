#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_1863<'a>(p_plan: Option<crate::wire_json::JsonRef<'a>>, p_key: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("Bucket", super::LinkedProjection::Input(super::linked_property(p_plan,"bucket",false)?)), ("Region", super::LinkedProjection::Value(super::LinkedValue::Text((crate::scalar_declarations::port_desktop_cos_e2092afa1616::C_DESKTOP_COS_REGION).to_vec()))), ("Key", super::LinkedProjection::Input(p_key))]))
}

