#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_RAW_OUTPUT_MAX_BYTES: f64 = f64::from_bits(0x417312d000000000);

pub const C_SEARCH_TIMEOUT_MS: f64 = f64::from_bits(0x40dd4c0000000000);

pub const C_SEARCH_GRACE_MS: f64 = f64::from_bits(0x40a7700000000000);

pub const C_SEARCH_META_MAX_BYTES: f64 = f64::from_bits(0x40f0000000000000);

pub(crate) fn f_stderrExcerpt(p_stderrText: &[u16], p_truncated: bool) -> Vec<u16> {
    let v_text = crate::scalar_ops::trim(p_stderrText).to_vec();
    if (((v_text.as_slice()).len() as f64) == f64::from_bits(0x0000000000000000)) {
        return ((&[] as &[u16])).to_vec();
    }
    return (if p_truncated { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(v_text.as_slice()); template_units.extend_from_slice(&[32u16, 91u16, 115u16, 116u16, 100u16, 101u16, 114u16, 114u16, 32u16, 116u16, 114u16, 117u16, 110u16, 99u16, 97u16, 116u16, 101u16, 100u16, 93u16][..]); template_units } } else { (v_text.as_slice()).to_vec() });
}

