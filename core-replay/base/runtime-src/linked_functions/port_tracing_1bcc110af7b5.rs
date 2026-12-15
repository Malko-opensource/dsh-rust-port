#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_4079<'a>(p_record: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(super::linked_property(p_record,"header",false)?,"id",false)?), super::LinkedProjection::Input(p_record)]))
}

