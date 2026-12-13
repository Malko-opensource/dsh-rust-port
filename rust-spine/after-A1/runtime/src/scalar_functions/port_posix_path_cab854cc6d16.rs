#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_SEP: &[u16] = &[47u16];

pub fn f_isAbsolute(p_path: &[u16]) -> bool {
    return (p_path).starts_with(C_SEP);
}

pub fn f_toNamespacedPath(p_path: &[u16]) -> Vec<u16> {
    return (p_path).to_vec();
}

