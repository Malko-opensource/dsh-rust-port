#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_3814<'a>(p_segment: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_segment,"uuid",false)?), super::LinkedProjection::Input(super::linked_property(p_segment,"base",false)?)]))
}

