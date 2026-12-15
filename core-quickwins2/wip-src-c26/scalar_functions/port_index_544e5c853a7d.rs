#![allow(
    non_snake_case,
    non_upper_case_globals,
    unused_parens,
    unused_variables,
    dead_code
)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> =
        std::sync::OnceLock::new();
    COMPILED
        .get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]\z", &[0, 55296, 56320], false))
}

pub fn f_truncateWithoutSplittingSurrogatePair(p_text: &[u16], p_maxChars: f64) -> Vec<u16> {
    if (((p_text).len() as f64) <= p_maxChars) {
        return (p_text).to_vec();
    }
    let v_capped =
        crate::scalar_ops::slice(p_text, f64::from_bits(0x0000000000000000), Some(p_maxChars))
            .to_vec();
    return (if pattern_0().test(v_capped.as_slice()) {
        crate::scalar_ops::slice(
            v_capped.as_slice(),
            f64::from_bits(0x0000000000000000),
            Some(f64::from_bits(0xbff0000000000000)),
        )
        .to_vec()
    } else {
        (v_capped.as_slice()).to_vec()
    });
}
