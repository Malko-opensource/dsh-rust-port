#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_contains(p_root: &[u16], p_path: &[u16]) -> bool {
    return (((p_root == &[47u16][..]) || (p_path == p_root)) || (p_path).starts_with(({ let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_root); template_units.extend_from_slice(&[47u16][..]); template_units }).as_slice()));
}

