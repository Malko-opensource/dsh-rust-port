#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_6377<'a>(p_value: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("v", super::LinkedProjection::Value(super::LinkedValue::Number({ use crate::data_values::Declaration as D; match &crate::data_modules::lookup("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "INSPECTOR_PROTOCOL_VERSION" && *public && !*alias).expect("generated binding").3 { D::Number(v) => *v, _ => unreachable!("generated primitive") } }))), ("t", super::LinkedProjection::Value(super::LinkedValue::Text(vec![115, 111, 117, 114, 99, 101, 47, 114, 101, 106, 101, 99, 116, 101, 100]))), ("code", super::LinkedProjection::Input(super::linked_property(p_value,"code",false)?)), ("message", super::LinkedProjection::Input(super::linked_property(p_value,"message",false)?))]))
}

