use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("PLATFORM_IPC", true, false, D::Object(&[("bootstrap", D::Text("dsh-platform:bootstrap")),
("localeChanged", D::Text("dsh-platform:locale-changed")),
("open", D::Text("dsh-platform:open")),
("bounds", D::Text("dsh-platform:bounds")),
("close", D::Text("dsh-platform:close"))])),
];
