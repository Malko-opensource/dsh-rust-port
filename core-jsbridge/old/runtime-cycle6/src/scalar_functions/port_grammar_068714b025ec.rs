#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]", &[0, 92, 94], true))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x05]([\x00\x02\x04-\x06\x08])", &[0, 10, 11, 13, 14, 92, 93, 8232, 8234], true))
}

fn pattern_2() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A(?:[\x05][\x03\x09][\x01\x03\x07\x09\x0b]*[\x02]){0,1}[\x03\x09][\x01\x03\x07\x09\x0b]*\z", &[0, 45, 47, 48, 58, 64, 65, 95, 96, 97, 123, 126, 127], true))
}

pub(crate) fn f_escapeLabel(p_label: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_label, &[92u16, 36u16, 38u16][..], true);
}

pub(crate) fn f_unescapeLabel(p_label: &[u16]) -> Vec<u16> {
    return pattern_1().replace(p_label, &[36u16, 49u16][..], true);
}

pub fn f_isPluginPackageName(p_value: &[u16]) -> bool {
    return pattern_2().test(p_value);
}

