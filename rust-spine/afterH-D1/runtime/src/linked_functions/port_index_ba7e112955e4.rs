#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_31489<'a>(p_group: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_group,"path",false)?), super::LinkedProjection::Input(super::linked_property(p_group,"newestAt",false)?)]))
}

pub(crate) fn f_linked_callable_at_31582<'a>(p_id: Option<crate::wire_json::JsonRef<'a>>, p_index: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(p_id), super::LinkedProjection::Input(p_index)]))
}

