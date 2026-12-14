#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_8360<'a>(p_state: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("turns", super::LinkedProjection::Input(super::linked_property(p_state,"turns",false)?)), ("steps", super::LinkedProjection::Input(super::linked_property(p_state,"steps",false)?)), ("llmMs", super::LinkedProjection::Input(super::linked_property(p_state,"llmMs",false)?)), ("toolMs", super::LinkedProjection::Input(super::linked_property(p_state,"toolMs",false)?)), ("ttftMs", super::LinkedProjection::Input(super::linked_property(p_state,"ttftMs",false)?)), ("ttftSteps", super::LinkedProjection::Input(super::linked_property(p_state,"ttftSteps",false)?)), ("decodeMs", super::LinkedProjection::Input(super::linked_property(p_state,"decodeMs",false)?)), ("decodeTokens", super::LinkedProjection::Input(super::linked_property(p_state,"decodeTokens",false)?))]))
}

