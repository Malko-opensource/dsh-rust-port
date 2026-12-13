#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_21527<'a>(p_operation: Option<crate::wire_json::JsonRef<'a>>, p_goal: Option<crate::wire_json::JsonRef<'a>>, p_roundsStarted: Option<crate::wire_json::JsonRef<'a>>, p_createdAt: Option<crate::wire_json::JsonRef<'a>>, p_updatedAt: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("kind", super::LinkedProjection::Value(super::LinkedValue::Text(vec![103, 111, 97, 108, 47, 99, 104, 97, 110, 103, 101]))), ("version", super::LinkedProjection::Value(super::LinkedValue::Number(crate::scalar_declarations::port_runtime_dc6debb91e83::C_GOAL_CHANGE_VERSION))), ("operation", super::LinkedProjection::Input(p_operation)), ("goal", super::LinkedProjection::Input(p_goal)), ("roundsStarted", super::LinkedProjection::Input(p_roundsStarted)), ("createdAt", super::LinkedProjection::Input(p_createdAt)), ("updatedAt", super::LinkedProjection::Input(p_updatedAt))]))
}

