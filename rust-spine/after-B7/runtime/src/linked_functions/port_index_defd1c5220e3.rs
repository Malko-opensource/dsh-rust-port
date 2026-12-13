#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_16005<'a>(p_task: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("id", super::LinkedProjection::Input(super::linked_property(super::linked_property(p_task,"record",false)?,"id",false)?)), ("label", super::LinkedProjection::Input(super::linked_property(super::linked_property(p_task,"record",false)?,"title",false)?))]))
}

