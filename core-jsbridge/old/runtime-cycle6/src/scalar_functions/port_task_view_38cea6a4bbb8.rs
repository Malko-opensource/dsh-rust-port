#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_scopesOverlap(p_left: &[u16], p_right: &[u16]) -> bool {
    return (((p_left == p_right) || (p_left).starts_with(({ let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_right); template_units.extend_from_slice(&[47u16][..]); template_units }).as_slice())) || (p_right).starts_with(({ let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_left); template_units.extend_from_slice(&[47u16][..]); template_units }).as_slice()));
}

