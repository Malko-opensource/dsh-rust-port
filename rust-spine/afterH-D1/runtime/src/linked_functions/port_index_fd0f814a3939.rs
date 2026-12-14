#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_2301<'a>(p_config: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("kind", super::LinkedProjection::Value(super::LinkedValue::Text(vec![103, 108, 111, 98, 97, 108]))), ("name", super::LinkedProjection::Value(super::LinkedValue::Text((crate::scalar_declarations::port_contact_config_d7aacf411431::C_CONTACT_CONFIG_GLOBAL).to_vec()))), ("value", super::LinkedProjection::Object(vec![("contactFormUrl", super::LinkedProjection::Input(super::linked_property(p_config,"contactFormUrl",false)?)), ("contactSource", super::LinkedProjection::Input(super::linked_property(p_config,"contactSource",false)?))]))]))
}

