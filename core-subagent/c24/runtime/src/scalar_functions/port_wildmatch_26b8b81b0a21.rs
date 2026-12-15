#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03\x05\x07\x09\x0b]", &[0, 36, 37, 40, 44, 45, 48, 63, 64, 91, 95, 123, 126], false))
}

pub(crate) fn f_literal(p_char: &[u16]) -> Vec<u16> {
    return (if pattern_0().test(p_char) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[92u16][..]); template_units.extend_from_slice(p_char); template_units } } else { (p_char).to_vec() });
}

