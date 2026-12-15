#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A(?:[\x01\x03\x05]{40}|[\x01\x03\x05]{64})\z", &[0, 48, 58, 65, 71, 97, 103], false))
}

pub fn f_isCommit(p_value: &[u16]) -> bool {
    return pattern_0().test(p_value);
}

pub(crate) fn f_compareText(p_left: &[u16], p_right: &[u16]) -> f64 {
    return (if (p_left < p_right) { f64::from_bits(0xbff0000000000000) } else { (if (p_left > p_right) { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0x0000000000000000) }) });
}

