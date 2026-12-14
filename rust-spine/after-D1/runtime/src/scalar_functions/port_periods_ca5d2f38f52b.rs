#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_formatDuration(p_ms: f64) -> Vec<u16> {
    let v_seconds = crate::scalar_ops::max(&[f64::from_bits(0x0000000000000000), ((p_ms / f64::from_bits(0x408f400000000000))).floor()]);
    if (v_seconds < f64::from_bits(0x404e000000000000)) {
        return { let mut template_units = Vec::<u16>::new(); template_units.extend(crate::scalar_ops::number_text(v_seconds).encode_utf16()); template_units.extend_from_slice(&[115u16][..]); template_units };
    }
    if (v_seconds < f64::from_bits(0x40ac200000000000)) {
        return { let mut template_units = Vec::<u16>::new(); template_units.extend(crate::scalar_ops::number_text(((v_seconds / f64::from_bits(0x404e000000000000))).floor()).encode_utf16()); template_units.extend_from_slice(&[109u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text((v_seconds % f64::from_bits(0x404e000000000000))).encode_utf16()); template_units.extend_from_slice(&[115u16][..]); template_units };
    }
    return { let mut template_units = Vec::<u16>::new(); template_units.extend(crate::scalar_ops::number_text(((v_seconds / f64::from_bits(0x40ac200000000000))).floor()).encode_utf16()); template_units.extend_from_slice(&[104u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text((((v_seconds % f64::from_bits(0x40ac200000000000)) / f64::from_bits(0x404e000000000000))).floor()).encode_utf16()); template_units.extend_from_slice(&[109u16][..]); template_units };
}

