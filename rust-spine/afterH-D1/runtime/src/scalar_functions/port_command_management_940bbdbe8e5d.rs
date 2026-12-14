#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_format(p_text: &[u16], p_path: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text(p_text, &[123u16, 112u16, 97u16, 116u16, 104u16, 125u16][..], p_path, false);
}

