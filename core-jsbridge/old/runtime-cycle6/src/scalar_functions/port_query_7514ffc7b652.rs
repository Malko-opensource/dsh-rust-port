#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_FTS_HIGHLIGHT_START: &[u16] = &[64976u16];

pub const C_FTS_HIGHLIGHT_END: &[u16] = &[64977u16];

pub const C_SQLITE_PORTABLE_VARIABLE_LIMIT: f64 = f64::from_bits(0x40dfff8000000000);

pub const C_SQLITE_FTS5_OUTER_PREDICATE_LIMIT: f64 = f64::from_bits(0x402c000000000000);

pub fn f_quoteFtsData(p_query: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[34u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text(p_query, &[34u16][..], &[34u16, 34u16][..], true)).as_slice()); template_units.extend_from_slice(&[34u16][..]); template_units };
}

pub fn f_sanitizeFtsText(p_text: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_text, &[0u16][..], &[65533u16][..], true)).as_slice(), C_FTS_HIGHLIGHT_START, &[65533u16][..], true)).as_slice(), C_FTS_HIGHLIGHT_END, &[65533u16][..], true);
}

