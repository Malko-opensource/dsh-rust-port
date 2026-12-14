#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_summaryLine(p_description: &[u16]) -> Vec<u16> {
    let v_line = crate::scalar_ops::join_units(&(crate::scalar_ops::split_units_limited(p_description, &[10u16][..], f64::from_bits(0x3ff0000000000000))), (&[] as &[u16]));
    return (if (((v_line.as_slice()).len() as f64) > f64::from_bits(0x4054000000000000)) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(v_line.as_slice(), f64::from_bits(0x0000000000000000), Some(f64::from_bits(0x4053c00000000000))).to_vec()).as_slice()); template_units.extend_from_slice(&[8230u16][..]); template_units } } else { (v_line.as_slice()).to_vec() });
}

