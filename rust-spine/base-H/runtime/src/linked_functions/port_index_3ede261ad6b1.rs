#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_8078<'a>(p__args: Option<crate::wire_json::JsonRef<'a>>, p_value: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("path", super::LinkedProjection::Input(super::linked_property(p_value,"path",false)?)), ("file", super::LinkedProjection::Input(super::linked_property(p_value,"file",false)?))]))
}

pub(crate) fn f_linked_callable_at_10948<'a>(p__args: Option<crate::wire_json::JsonRef<'a>>, p_value: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("path", super::LinkedProjection::Input(super::linked_property(p_value,"path",false)?))]))
}

