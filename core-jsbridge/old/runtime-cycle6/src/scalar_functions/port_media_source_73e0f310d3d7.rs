#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_preview(p_src: &[u16]) -> Vec<u16> {
    let v_trimmed = crate::scalar_ops::trim(p_src).to_vec();
    return (if (((v_trimmed.as_slice()).len() as f64) <= f64::from_bits(0x405e000000000000)) { (v_trimmed.as_slice()).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(v_trimmed.as_slice(), f64::from_bits(0x0000000000000000), Some(f64::from_bits(0x405e000000000000))).to_vec()).as_slice()); template_units.extend_from_slice(&[8230u16][..]); template_units } });
}

