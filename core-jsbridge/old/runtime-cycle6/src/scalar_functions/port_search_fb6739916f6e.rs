#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03\x05\x07\x09\x0b]", &[0, 33, 34, 42, 43, 63, 64, 91, 94, 123, 124, 125, 126], false))
}

pub(crate) fn f_exclusion(p_path: &[u16]) -> Vec<u16> {
    let v_literal = pattern_0().replace(p_path, &[92u16, 36u16, 38u16][..], true);
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[45u16, 45u16, 103u16, 108u16, 111u16, 98u16, 61u16, 33u16][..]); template_units.extend_from_slice(((if (crate::scalar_ops::index(p_path, &[47u16][..], false) >= 0.0) { (&[47u16][..]).to_vec() } else { ((&[] as &[u16])).to_vec() })).as_slice()); template_units.extend_from_slice(v_literal.as_slice()); template_units };
}

