#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_1268<'a>(p_value: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("schemaVersion", super::LinkedProjection::Value(super::LinkedValue::Number(1f64))), ("version", super::LinkedProjection::Input(super::linked_property(p_value,"version",false)?)), ("hostProtocolVersion", super::LinkedProjection::Value(super::LinkedValue::Number({ use crate::data_values::Declaration as D; match &crate::data_modules::lookup("apps/desktop/src/host-protocol.ts").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "DESKTOP_HOST_PROTOCOL_VERSION" && *public && !*alias).expect("generated binding").3 { D::Number(v) => *v, _ => unreachable!("generated primitive") } }))), ("nodeVersion", super::LinkedProjection::Input(super::linked_property(p_value,"nodeVersion",false)?)), ("pnpmVersion", super::LinkedProjection::Input(super::linked_property(p_value,"pnpmVersion",false)?))]))
}

