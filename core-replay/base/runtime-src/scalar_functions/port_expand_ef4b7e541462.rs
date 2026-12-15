#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03]|[\x05][\x00-\x06\x08]*[\x07]", &[0, 42, 43, 63, 64, 91, 92, 93, 94], false))
}

pub fn f_isGlobPattern(p_word: &[u16]) -> bool {
    return pattern_0().test(p_word);
}

