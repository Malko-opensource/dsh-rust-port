#![allow(non_snake_case, unused_variables, dead_code)]
mod body_archiveUrl {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]+\z", &[0, 47, 48], true))
}

pub fn f___wire_fieldbody(p___wire_field0: &[u16], p___wire_field1: &[u16], p___wire_field2: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((pattern_0().replace(p___wire_field0, (&[] as &[u16]), false)).as_slice()); template_units.extend_from_slice(&[47u16][..]); template_units.extend_from_slice(p___wire_field1); template_units.extend_from_slice(&[47u16, 116u16, 97u16, 114u16, 46u16, 103u16, 122u16, 47u16][..]); template_units.extend_from_slice(p___wire_field2); template_units };
}


}
pub fn f_archiveUrl(p_base: &[u16], p_selection: &crate::wire_records::port_types_e57d44ec6268::T_UpstreamSkillSelection) -> Vec<u16> {
    body_archiveUrl::f___wire_fieldbody(p_base, (&(p_selection).f_repository).0.as_slice(), (&(p_selection).f_commit).0.as_slice())
}
