#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_THREAD_PERMISSION_PARAMS() -> Value {
    const LITERAL: D = D::Object(&[("never", D::Object(&[("approvalPolicy", D::Text("never"))])),
("approve-for-me", D::Object(&[("approvalPolicy", D::Text("on-request")),
("approvalsReviewer", D::Text("auto_review")),
("sandbox", D::Text("workspace-write"))])),
("dangerously-bypass-approvals-and-sandbox", D::Object(&[("approvalPolicy", D::Text("never")),
("sandbox", D::Text("danger-full-access"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
