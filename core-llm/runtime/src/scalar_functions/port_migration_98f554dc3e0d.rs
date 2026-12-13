#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_legacyMessageId(p_sessionId: &[u16], p_seq: f64) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[108u16, 101u16, 103u16, 97u16, 99u16, 121u16, 45u16, 109u16, 101u16, 115u16, 115u16, 97u16, 103u16, 101u16, 58u16][..]); template_units.extend_from_slice(p_sessionId); template_units.extend_from_slice(&[58u16][..]); template_units.extend(crate::scalar_ops::number_text(p_seq).encode_utf16()); template_units };
}

