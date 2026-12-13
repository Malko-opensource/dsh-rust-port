#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_relativePath(p_value: &[u16]) -> bool {
    return ((((((p_value).len() as f64) > f64::from_bits(0x0000000000000000)) && (!(crate::scalar_ops::index(p_value, &[92u16][..], false) >= 0.0))) && (!(crate::scalar_ops::index(p_value, &[58u16][..], false) >= 0.0))) && (crate::scalar_ops::split_units(p_value, &[47u16][..])).iter().all(|piece_part| (((((piece_part.as_slice()).len() as f64) > f64::from_bits(0x0000000000000000)) && (piece_part.as_slice() != &[46u16][..])) && (piece_part.as_slice() != &[46u16, 46u16][..]))));
}

