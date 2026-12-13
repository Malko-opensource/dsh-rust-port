#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_1291<'a>(p_part: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_part,"type",false)?), super::LinkedProjection::Input(super::linked_property(p_part,"value",false)?)]))
}

