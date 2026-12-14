#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_endpointOf(p_namespace: &[u16], p_method: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_namespace); template_units.extend_from_slice(&[47u16][..]); template_units.extend_from_slice(p_method); template_units };
}

