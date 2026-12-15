use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("internals", true, false, D::Object(&[("catalog", D::Object(&[]))])),
];
