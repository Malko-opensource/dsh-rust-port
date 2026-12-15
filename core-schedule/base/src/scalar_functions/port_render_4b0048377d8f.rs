#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DEFAULT_MAX_LOCATIONS: f64 = f64::from_bits(0x4059000000000000);

pub const C_DEFAULT_MAX_RESULT_CHARS: f64 = f64::from_bits(0x40cf400000000000);

pub(crate) fn f_boundResult(p_text: &[u16], p_maxChars: f64, p_label: &[u16]) -> Vec<u16> {
    if (((p_text).len() as f64) <= p_maxChars) {
        return (p_text).to_vec();
    }
    let v_notice = { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[10u16, 8230u16, 32u16][..]); template_units.extend_from_slice(p_label); template_units.extend_from_slice(&[32u16, 116u16, 114u16, 117u16, 110u16, 99u16, 97u16, 116u16, 101u16, 100u16, 32u16, 40u16, 108u16, 105u16, 109u16, 105u16, 116u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(p_maxChars).encode_utf16()); template_units.extend_from_slice(&[32u16, 99u16, 104u16, 97u16, 114u16, 97u16, 99u16, 116u16, 101u16, 114u16, 115u16, 41u16, 46u16][..]); template_units };
    if (((v_notice.as_slice()).len() as f64) >= p_maxChars) {
        return crate::scalar_ops::slice(v_notice.as_slice(), f64::from_bits(0x0000000000000000), Some(p_maxChars)).to_vec();
    }
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_text, f64::from_bits(0x0000000000000000), Some((p_maxChars - ((v_notice.as_slice()).len() as f64)))).to_vec()).as_slice()); template_units.extend_from_slice(v_notice.as_slice()); template_units };
}

