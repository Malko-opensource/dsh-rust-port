#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_failureAdvice() -> Value {
    const LITERAL: D = D::Object(&[("installation", D::Text("Install and authenticate the selected runtime before retrying.")),
("startup", D::Text("Check the runtime installation, authentication, and launch settings.")),
("turn", D::Text("Check the selected runtime and its account before retrying.")),
("abort", D::Text("The runtime did not accept interruption; session disposal was requested.")),
("dispose", D::Text("The runtime may still be active; check it before starting another task."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_OAR_FAILURE_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("OAR_INVALID_TASK"),
D::Text("OAR_RUNTIME_UNAVAILABLE"),
D::Text("OAR_START_FAILED"),
D::Text("OAR_TURN_FAILED"),
D::Text("OAR_ABORT_FAILED"),
D::Text("OAR_DISPOSE_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_stageCodes() -> Value {
    const LITERAL: D = D::Object(&[("installation", D::Text("OAR_RUNTIME_UNAVAILABLE")),
("startup", D::Text("OAR_START_FAILED")),
("turn", D::Text("OAR_TURN_FAILED")),
("abort", D::Text("OAR_ABORT_FAILED")),
("dispose", D::Text("OAR_DISPOSE_FAILED"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
