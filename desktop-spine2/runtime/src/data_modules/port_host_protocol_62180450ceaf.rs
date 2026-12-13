use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("DESKTOP_HOST_PROTOCOL_VERSION", true, false, D::Number(f64::from_bits(0x4014000000000000))),
];
