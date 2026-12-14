#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_joinPath(p_dir: &[u16], p_name: &[u16]) -> Vec<u16> {
    return (if (p_dir == (&[] as &[u16])) { (p_name).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_dir); template_units.extend_from_slice(&[47u16][..]); template_units.extend_from_slice(p_name); template_units } });
}

