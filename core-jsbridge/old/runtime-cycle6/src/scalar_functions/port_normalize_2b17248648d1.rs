#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03\x05\x07\x09\x0b]", &[0, 36, 37, 40, 44, 46, 47, 63, 64, 91, 95, 123, 126], false))
}

pub(crate) fn f_escapeRegExp(p_value: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_value, &[92u16, 36u16, 38u16][..], true);
}

