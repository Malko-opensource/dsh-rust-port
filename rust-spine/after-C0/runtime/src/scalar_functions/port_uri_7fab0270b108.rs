#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_SESSION_REFERENCE_SCHEME: &[u16] = &[100u16, 115u16, 104u16, 45u16, 115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 58u16];

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]", &[0, 92, 94], true))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x05]([\x00\x02\x04-\x06\x08])", &[0, 10, 11, 13, 14, 92, 93, 8232, 8234], true))
}

pub(crate) fn f_escapeLabel(p_label: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_label, &[92u16, 36u16, 38u16][..], true);
}

pub(crate) fn f_unescapeLabel(p_label: &[u16]) -> Vec<u16> {
    return pattern_1().replace(p_label, &[36u16, 49u16][..], true);
}

