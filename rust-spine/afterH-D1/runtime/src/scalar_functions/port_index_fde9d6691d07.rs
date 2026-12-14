#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_TRUNCATION_NOTICE: &[u16] = &[10u16, 8230u16, 32u16, 91u16, 116u16, 114u16, 117u16, 110u16, 99u16, 97u16, 116u16, 101u16, 100u16, 93u16];

pub const C_name: &[u16] = &[116u16, 111u16, 111u16, 108u16, 45u16, 114u16, 97u16, 108u16, 112u16, 104u16];

pub(crate) fn f_boundResult(p_text: &[u16], p_maxChars: f64) -> Vec<u16> {
    if (((p_text).len() as f64) <= p_maxChars) {
        return (p_text).to_vec();
    }
    if (p_maxChars <= ((C_TRUNCATION_NOTICE).len() as f64)) {
        return crate::scalar_ops::slice(C_TRUNCATION_NOTICE, f64::from_bits(0x0000000000000000), Some(p_maxChars)).to_vec();
    }
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_text, f64::from_bits(0x0000000000000000), Some((p_maxChars - ((C_TRUNCATION_NOTICE).len() as f64)))).to_vec()).as_slice()); template_units.extend_from_slice(C_TRUNCATION_NOTICE); template_units };
}

