#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_MINUTE_MS: f64 = f64::from_bits(0x40ed4c0000000000);

pub const C_TIMELINE_CONFIG_ID: &[u16] = &[116u16, 105u16, 109u16, 101u16, 108u16, 105u16, 110u16, 101u16, 45u16, 101u16, 120u16, 112u16, 101u16, 114u16, 105u16, 109u16, 101u16, 110u16, 116u16, 97u16, 108u16];

pub const C_PROMPT_LIMIT: f64 = f64::from_bits(0x40e0000000000000);

pub const C_MAX_ANNOTATIONS: f64 = f64::from_bits(0x4080000000000000);

pub fn f_minuteAt(p_time: f64) -> f64 {
    return (((p_time / C_MINUTE_MS)).floor() * C_MINUTE_MS);
}

