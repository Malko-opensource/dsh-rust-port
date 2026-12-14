#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_tailOf(p_id: &[u16]) -> Vec<u16> {
    return crate::scalar_ops::slice(p_id, (crate::scalar_ops::index(p_id, &[47u16][..], true) + f64::from_bits(0x3ff0000000000000)), None).to_vec();
}

