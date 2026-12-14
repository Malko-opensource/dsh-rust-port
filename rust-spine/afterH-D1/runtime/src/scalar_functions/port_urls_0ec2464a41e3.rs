#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03\x05\x07\x09]+\z", &[0, 45, 47, 48, 58, 65, 91, 95, 96, 97, 123], false))
}

pub fn f_isSegment(p_value: &[u16]) -> bool {
    return ((pattern_0().test(p_value) && (p_value != &[46u16][..])) && (p_value != &[46u16, 46u16][..]));
}

