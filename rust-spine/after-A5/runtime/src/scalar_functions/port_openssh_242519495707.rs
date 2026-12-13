#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_shellQuote(p_word: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[39u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text(p_word, &[39u16][..], &[39u16, 92u16, 39u16, 39u16][..], true)).as_slice()); template_units.extend_from_slice(&[39u16][..]); template_units };
}

