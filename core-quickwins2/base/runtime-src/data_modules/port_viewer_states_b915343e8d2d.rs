use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("VIEWER_STATE_REACH", true, false, D::Object(&[("share-not-found", D::Text("terminal")),
("share-stopped", D::Text("terminal")),
("share-expired", D::Text("terminal")),
("owner-offline", D::Text("retryable")),
("sign-in-expired", D::Text("terminal")),
("access-denied", D::Text("terminal")),
("relay-unreachable", D::Text("retryable"))])),
];
