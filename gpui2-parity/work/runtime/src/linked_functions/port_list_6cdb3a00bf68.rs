#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_1620(p_limit: f64) -> bool {
    return (((!crate::scalar_ops::safe_integer(p_limit)) || (p_limit < f64::from_bits(0x3ff0000000000000))) || (p_limit > crate::scalar_declarations::port_list_6cdb3a00bf68::C_MAX_PAGE_LIMIT));
}

pub(crate) fn f_linked_callable_at_2482<'a>(p_workspace: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("workspace_id", super::LinkedProjection::Input(super::linked_property(p_workspace,"id",false)?)), ("title", super::LinkedProjection::Input(super::linked_property(p_workspace,"title",false)?)), ("path", super::LinkedProjection::Input(super::linked_property(p_workspace,"path",false)?)), ("created_at", super::LinkedProjection::Input(super::linked_property(p_workspace,"createdAt",false)?)), ("updated_at", super::LinkedProjection::Input(super::linked_property(p_workspace,"updatedAt",false)?))]))
}

