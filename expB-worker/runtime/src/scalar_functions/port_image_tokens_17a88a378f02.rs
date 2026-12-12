#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_PATCH_SIZE: f64 = f64::from_bits(0x402c000000000000);

const C_DOWNSAMPLE_RATIO: f64 = f64::from_bits(0x4008000000000000);

pub(crate) fn f_intDiv(p_value: f64, p_divisor: f64) -> f64 {
    return ((p_value / p_divisor)).floor();
}

pub(crate) fn f_ceilDiv(p_value: f64, p_divisor: f64) -> f64 {
    return ((((p_value + p_divisor) - f64::from_bits(0x3ff0000000000000)) / p_divisor)).floor();
}

pub(crate) fn f_gridTokens(p_gridHeight: f64, p_gridWidth: f64) -> f64 {
    return ((p_gridHeight * (p_gridWidth + f64::from_bits(0x3ff0000000000000))) + f64::from_bits(0x4000000000000000));
}

pub(crate) fn f_gridCells(p_paddedLength: f64) -> f64 {
    return f_ceilDiv(f_intDiv(p_paddedLength, C_PATCH_SIZE), C_DOWNSAMPLE_RATIO);
}

