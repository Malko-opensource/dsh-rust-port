#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_6811<'a>(p_file: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("variantId", super::LinkedProjection::Input(super::linked_property(super::linked_property(p_file,"version",false)?,"variantId",false)?)), ("fileId", super::LinkedProjection::Input(super::linked_property(p_file,"fileId",false)?))]))
}

