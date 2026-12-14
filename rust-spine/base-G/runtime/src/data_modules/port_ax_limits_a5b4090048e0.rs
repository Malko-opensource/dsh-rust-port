use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("AX_TRAVERSAL_MAX", true, false, D::Object(&[("maxElements", D::Number(f64::from_bits(0x40f86a0000000000))),
("maxDepth", D::Number(f64::from_bits(0x4080000000000000)))])),
];
