#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_3471<'a>(p_args: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("card", super::LinkedProjection::Value(super::LinkedValue::Text(vec![103, 101, 110, 101, 114, 105, 99]))), ("kind", super::LinkedProjection::Value(super::LinkedValue::Text(vec![111, 116, 104, 101, 114]))), ("title", super::LinkedProjection::Value(super::LinkedValue::Text(vec![83, 101, 110, 100, 32, 109, 101, 115, 115, 97, 103, 101]))), ("rawInput", super::LinkedProjection::Input(super::linked_property(p_args,"session_id",false)?)), ("content", super::LinkedProjection::Array(vec![super::LinkedProjection::Object(vec![("type", super::LinkedProjection::Value(super::LinkedValue::Text(vec![116, 101, 120, 116]))), ("text", super::LinkedProjection::Input(super::linked_property(p_args,"message",false)?))])]))]))
}

