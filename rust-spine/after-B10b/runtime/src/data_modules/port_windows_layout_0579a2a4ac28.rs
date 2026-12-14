use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("WINDOWS_TITLEBAR_HEIGHT", true, false, D::Number(f64::from_bits(0x4044000000000000))),
];
