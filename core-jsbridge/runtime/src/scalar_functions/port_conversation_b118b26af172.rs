#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x00\x02]", &[0, 32, 127, 128], true))
}

pub(crate) fn f_fileDisplayName(p_name: &[u16]) -> Vec<u16> {
    let v_leaf = crate::scalar_ops::slice(p_name, (crate::scalar_ops::max(&[crate::scalar_ops::index(p_name, &[47u16][..], true), crate::scalar_ops::index(p_name, &[92u16][..], true)]) + f64::from_bits(0x3ff0000000000000)), None).to_vec();
    let v_clean = crate::scalar_ops::trim((pattern_0().replace(v_leaf.as_slice(), (&[] as &[u16]), true)).as_slice()).to_vec();
    return (if (((v_clean.as_slice()).len() as f64) == f64::from_bits(0x0000000000000000)) { (&[102u16, 105u16, 108u16, 101u16][..]).to_vec() } else { (v_clean.as_slice()).to_vec() });
}

