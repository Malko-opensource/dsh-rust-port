#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_errorCodes() -> Value {
    const LITERAL: D = D::Array(&[D::Text("ENVIRONMENT_SSH_NODE_NOT_FOUND"),
D::Text("ENVIRONMENT_SSH_DEPENDENCY_MISSING"),
D::Text("ENVIRONMENT_SSH_NODE_UNSUPPORTED"),
D::Text("ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE"),
D::Text("ENVIRONMENT_SSH_BOOTSTRAP_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
