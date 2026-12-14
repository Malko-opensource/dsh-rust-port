#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_callable_at_8772<'a>(p_raw: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("raw", super::LinkedProjection::Input(p_raw))]))
}

