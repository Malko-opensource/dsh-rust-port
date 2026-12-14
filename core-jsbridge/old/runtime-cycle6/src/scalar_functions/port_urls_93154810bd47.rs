#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03\x05\x07\x09]+\z", &[0, 45, 47, 48, 58, 65, 91, 95, 96, 97, 123], false))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A(?:[\x01\x03\x05]{40}|[\x01\x03\x05]{64})\z", &[0, 48, 58, 65, 71, 97, 103], false))
}

pub fn f_isSegment(p_value: &[u16]) -> bool {
    return ((pattern_0().test(p_value) && (p_value != &[46u16][..])) && (p_value != &[46u16, 46u16][..]));
}

pub fn f_isCommit(p_value: &[u16]) -> bool {
    return pattern_1().test(p_value);
}

