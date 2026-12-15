use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("DEFAULT_RECORD_FORMAT", true, false, D::Text("per-event")),
];
