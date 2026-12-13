#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_base64Length(p_bytes: f64) -> f64 {
    return (((p_bytes / f64::from_bits(0x4008000000000000))).ceil() * f64::from_bits(0x4010000000000000));
}

