use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("MANDATORY_IPC", true, false, D::Object(&[("status", D::Text("dsh-desktop:mandatory-status")),
("state", D::Text("dsh-desktop:mandatory-state")),
("action", D::Text("dsh-desktop:mandatory-action"))])),
];
