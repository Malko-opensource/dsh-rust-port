#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_terminated(p_text: &[u16]) -> Vec<u16> {
    return (if ((p_text == (&[] as &[u16])) || (p_text).ends_with(&[10u16][..])) { (p_text).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_text); template_units.extend_from_slice(&[10u16][..]); template_units } });
}

