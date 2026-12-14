#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_defaultLabel(p_prompt: &[u16]) -> Vec<u16> {
    let v_newline = crate::scalar_ops::index(p_prompt, &[10u16][..], false);
    let v_line = (if (v_newline == f64::from_bits(0xbff0000000000000)) { (p_prompt).to_vec() } else { crate::scalar_ops::slice(p_prompt, f64::from_bits(0x0000000000000000), Some(v_newline)).to_vec() });
    return (if (((v_line.as_slice()).len() as f64) <= f64::from_bits(0x4048000000000000)) { (v_line.as_slice()).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(v_line.as_slice(), f64::from_bits(0x0000000000000000), Some(f64::from_bits(0x4047800000000000))).to_vec()).as_slice()); template_units.extend_from_slice(&[8230u16][..]); template_units } });
}

