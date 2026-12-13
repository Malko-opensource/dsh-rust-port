#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C___esModule: bool = true;

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03\x05]+\z", &[0, 48, 59, 65, 71, 97, 103], false))
}

pub fn f_isIPv6(p_value: &[u16]) -> bool {
    return ((crate::scalar_ops::index(p_value, &[58u16][..], false) >= 0.0) && pattern_0().test(p_value));
}

