#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_DAY_MS: f64 = f64::from_bits(0x4194997000000000);

pub(crate) fn f_dayOf(p_epoch: f64) -> f64 {
    return ((p_epoch / C_DAY_MS)).floor();
}

pub(crate) fn f_weekStartDay(p_day: f64, p_weekStart: f64) -> f64 {
    return (p_day - (((((p_day + f64::from_bits(0x4008000000000000)) - p_weekStart) % f64::from_bits(0x401c000000000000)) + f64::from_bits(0x401c000000000000)) % f64::from_bits(0x401c000000000000)));
}

pub(crate) fn f_floorStep(p_origin: f64, p_value: f64, p_step: f64) -> f64 {
    return (p_origin + ((((p_value - p_origin) / p_step)).floor() * p_step));
}

