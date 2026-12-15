use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("DSH_ENV_PREFIX", true, false, D::Text("DSH_")),
];
