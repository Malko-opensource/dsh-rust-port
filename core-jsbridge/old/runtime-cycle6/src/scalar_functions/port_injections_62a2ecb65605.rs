#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_escapeHtmlAttribute(p_value: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[38u16][..], &[38u16, 97u16, 109u16, 112u16, 59u16][..], true)).as_slice(), &[34u16][..], &[38u16, 113u16, 117u16, 111u16, 116u16, 59u16][..], true)).as_slice(), &[60u16][..], &[38u16, 108u16, 116u16, 59u16][..], true)).as_slice(), &[62u16][..], &[38u16, 103u16, 116u16, 59u16][..], true);
}

pub(crate) fn f_splice(p_html: &[u16], p_at: f64, p_markup: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_html, f64::from_bits(0x0000000000000000), Some(p_at)).to_vec()).as_slice()); template_units.extend_from_slice(p_markup); template_units.extend_from_slice((crate::scalar_ops::slice(p_html, p_at, None).to_vec()).as_slice()); template_units };
}

