#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_SOURCE_FRAME_OVERHEAD_BYTES: f64 = f64::from_bits(0x40b0000000000000);

const C_STATE_RECORD_OVERHEAD_BYTES: f64 = f64::from_bits(0x4090000000000000);

pub fn f_maxStatePayloadBytes(p_maxFrameBytes: f64) -> f64 {
    return ((p_maxFrameBytes - C_SOURCE_FRAME_OVERHEAD_BYTES) - C_STATE_RECORD_OVERHEAD_BYTES);
}

