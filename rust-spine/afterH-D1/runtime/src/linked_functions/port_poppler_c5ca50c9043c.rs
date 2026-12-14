#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_14192<'a>(p_outcome: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("outcome", super::LinkedProjection::Input(p_outcome))]))
}

pub(crate) fn f_linked_callable_at_14252<'a>(p_error: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("error", super::LinkedProjection::Input(p_error))]))
}

