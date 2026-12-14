#![allow(non_snake_case, unused_variables, dead_code)]
mod body_discussionOf {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03]{40}\z", &[0, 48, 58, 97, 103], false))
}

pub fn f___wire_fieldready(p___wire_field0: &[u16]) -> bool {
    return (if pattern_0().test(p___wire_field0) { true } else { false });
}

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> Vec<u16> {
    return (if pattern_0().test(p___wire_field0) { (p___wire_field0).to_vec() } else { ((&[] as &[u16])).to_vec() });
}


}
pub fn f_discussionOf(p_id: &crate::brands::port_types_38b7658d735e::T_ForgeThreadId) -> crate::wire::MaybeMissing<Vec<u16>> {
    if body_discussionOf::f___wire_fieldready((p_id).value().0.as_slice()) { crate::wire::MaybeMissing::Present(body_discussionOf::f___wire_fieldbody((p_id).value().0.as_slice())) } else { crate::wire::MaybeMissing::Missing }
}
