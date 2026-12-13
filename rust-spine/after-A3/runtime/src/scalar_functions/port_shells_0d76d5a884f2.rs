#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_executableName(p_path: &[u16]) -> Vec<u16> {
    return crate::scalar_ops::slice(p_path, (crate::scalar_ops::max(&[crate::scalar_ops::index(p_path, &[47u16][..], true), crate::scalar_ops::index(p_path, &[92u16][..], true)]) + f64::from_bits(0x3ff0000000000000)), None).to_vec();
}

