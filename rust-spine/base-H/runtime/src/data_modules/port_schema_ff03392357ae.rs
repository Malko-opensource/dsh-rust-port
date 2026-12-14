use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("SCHEMA_VERSION", true, false, D::Number(f64::from_bits(0x4008000000000000))),
    ("APPLICATION_ID", true, false, D::Number(f64::from_bits(0x41d114d410c00000))),
    ("TABLES", true, false, D::Array(&[D::Text("events"),
D::Text("segment_paths"),
D::Text("segments"),
D::Text("sessions"),
D::Text("cold_segments")])),
];
