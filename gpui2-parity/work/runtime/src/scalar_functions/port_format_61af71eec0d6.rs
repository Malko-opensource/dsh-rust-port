#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]", &[0, 38, 39], false))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]", &[0, 60, 61], false))
}

fn pattern_2() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]", &[0, 62, 63], false))
}

fn pattern_3() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]", &[0, 34, 35], false))
}

pub fn f_escapeAttribute(p_value: &[u16]) -> Vec<u16> {
    return pattern_3().replace((pattern_2().replace((pattern_1().replace((pattern_0().replace(p_value, &[38u16, 97u16, 109u16, 112u16, 59u16][..], true)).as_slice(), &[38u16, 108u16, 116u16, 59u16][..], true)).as_slice(), &[38u16, 103u16, 116u16, 59u16][..], true)).as_slice(), &[38u16, 113u16, 117u16, 111u16, 116u16, 59u16][..], true);
}

pub fn f_escapeText(p_value: &[u16]) -> Vec<u16> {
    return pattern_1().replace((pattern_0().replace(p_value, &[38u16, 97u16, 109u16, 112u16, 59u16][..], true)).as_slice(), &[38u16, 108u16, 116u16, 59u16][..], true);
}

