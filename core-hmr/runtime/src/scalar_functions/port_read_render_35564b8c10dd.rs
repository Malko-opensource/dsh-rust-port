#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_READ_MAX_LINE_LENGTH: f64 = f64::from_bits(0x409f400000000000);

pub(crate) fn f_truncateLine(p_line: &[u16], p_maxLineLength: f64) -> Vec<u16> {
    return (if (((p_line).len() as f64) > p_maxLineLength) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::substring(p_line, f64::from_bits(0x0000000000000000), Some(p_maxLineLength)).to_vec()).as_slice()); template_units.extend_from_slice(&[46u16, 46u16, 46u16, 32u16, 40u16, 108u16, 105u16, 110u16, 101u16, 32u16, 116u16, 114u16, 117u16, 110u16, 99u16, 97u16, 116u16, 101u16, 100u16, 32u16, 116u16, 111u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(p_maxLineLength).encode_utf16()); template_units.extend_from_slice(&[32u16, 99u16, 104u16, 97u16, 114u16, 115u16, 41u16][..]); template_units } } else { (p_line).to_vec() });
}

pub(crate) fn f_lineByteSize(p_line: &[u16], p_currentLineCount: f64) -> f64 {
    return (crate::scalar_ops::utf8_byte_length(p_line) + (if (p_currentLineCount > f64::from_bits(0x0000000000000000)) { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0x0000000000000000) }));
}

pub(crate) fn f_stripCarriageReturn(p_line: &[u16]) -> Vec<u16> {
    return (if (p_line).ends_with(&[13u16][..]) { crate::scalar_ops::slice(p_line, f64::from_bits(0x0000000000000000), Some(f64::from_bits(0xbff0000000000000))).to_vec() } else { (p_line).to_vec() });
}

