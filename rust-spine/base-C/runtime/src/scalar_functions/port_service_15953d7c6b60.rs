#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_typertKey(p_packageName: &[u16], p_name: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_packageName); template_units.extend_from_slice(&[35u16][..]); template_units.extend_from_slice(p_name); template_units };
}

