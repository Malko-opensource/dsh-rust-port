#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_LOCAL_FETCH_PROVIDER_ID: &[u16] = &[104u16, 116u16, 116u16, 112u16];

pub(crate) fn f_isRedirectStatus(p_status: f64) -> bool {
    return (((((p_status == f64::from_bits(0x4072d00000000000)) || (p_status == f64::from_bits(0x4072e00000000000))) || (p_status == f64::from_bits(0x4072f00000000000))) || (p_status == f64::from_bits(0x4073300000000000))) || (p_status == f64::from_bits(0x4073400000000000)));
}

