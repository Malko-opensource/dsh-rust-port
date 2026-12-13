#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_ACTIVITY_PREVIEW_CHARS: f64 = f64::from_bits(0x409f400000000000);

pub(crate) fn f_preview(p_text: &[u16]) -> Vec<u16> {
    return (if (((p_text).len() as f64) > C_ACTIVITY_PREVIEW_CHARS) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_text, f64::from_bits(0x0000000000000000), Some(C_ACTIVITY_PREVIEW_CHARS)).to_vec()).as_slice()); template_units.extend_from_slice(&[8230u16][..]); template_units } } else { (p_text).to_vec() });
}

