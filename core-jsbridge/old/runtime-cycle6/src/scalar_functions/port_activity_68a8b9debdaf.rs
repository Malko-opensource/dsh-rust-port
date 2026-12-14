#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_ACTIVITY_PAGE: f64 = f64::from_bits(0x4059000000000000);

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01][\x05][\x07][\x03]", &[0, 38, 39, 59, 60, 108, 109, 116, 117], false))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01][\x05][\x07][\x03]", &[0, 38, 39, 59, 60, 103, 104, 116, 117], false))
}

fn pattern_2() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01][\x07][\x0a][\x05][\x09][\x03]", &[0, 38, 39, 59, 60, 111, 112, 113, 114, 116, 117, 118], false))
}

fn pattern_3() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x03][\x01][\x05][\x07][\x09]", &[0, 35, 36, 38, 39, 51, 52, 57, 58, 59, 60], false))
}

fn pattern_4() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01][\x05][\x07][\x09][\x03]", &[0, 38, 39, 59, 60, 97, 98, 109, 110, 112, 113], false))
}

pub(crate) fn f_unescaped(p_text: &[u16]) -> Vec<u16> {
    return pattern_4().replace((pattern_3().replace((pattern_2().replace((pattern_1().replace((pattern_0().replace(p_text, &[60u16][..], true)).as_slice(), &[62u16][..], true)).as_slice(), &[34u16][..], true)).as_slice(), &[39u16][..], true)).as_slice(), &[38u16][..], true);
}

