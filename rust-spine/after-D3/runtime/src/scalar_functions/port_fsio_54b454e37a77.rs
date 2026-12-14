#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_normalizeLineEndings(p_content: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text(p_content, &[13u16, 10u16][..], &[10u16][..], true);
}

pub(crate) fn f_detectLineEndings(p_raw: &[u16]) -> Vec<u16> {
    let v_sample = crate::scalar_ops::slice(p_raw, f64::from_bits(0x0000000000000000), Some(f64::from_bits(0x40b0000000000000))).to_vec();
    let v_crlfCount = (((crate::scalar_ops::split_units(v_sample.as_slice(), &[13u16, 10u16][..])).len() as f64) - f64::from_bits(0x3ff0000000000000));
    let v_lfCount = ((((crate::scalar_ops::split_units(v_sample.as_slice(), &[10u16][..])).len() as f64) - f64::from_bits(0x3ff0000000000000)) - v_crlfCount);
    return (if (v_crlfCount > v_lfCount) { (&[67u16, 82u16, 76u16, 70u16][..]).to_vec() } else { (&[76u16, 70u16][..]).to_vec() });
}

