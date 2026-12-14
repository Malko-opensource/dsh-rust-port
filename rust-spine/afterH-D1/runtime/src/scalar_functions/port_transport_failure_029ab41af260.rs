#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_MAX_DETAIL_CHARS: f64 = f64::from_bits(0x407f400000000000);

pub(crate) fn f_bounded(p_detail: &[u16]) -> Vec<u16> {
    return (if (((p_detail).len() as f64) > C_MAX_DETAIL_CHARS) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_detail, f64::from_bits(0x0000000000000000), Some(C_MAX_DETAIL_CHARS)).to_vec()).as_slice()); template_units.extend_from_slice(&[8230u16][..]); template_units } } else { (p_detail).to_vec() });
}

