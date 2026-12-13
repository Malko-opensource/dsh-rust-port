use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("MAX_OFFICE_PIXEL_DIMENSION", true, false, D::Number(f64::from_bits(0x40b0000000000000))),
];
