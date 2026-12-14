#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_STAGEHAND_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("STAGEHAND_ACT_FAILED"),
D::Text("STAGEHAND_TAB_NOT_FOUND"),
D::Text("STAGEHAND_OPERATION_FAILED"),
D::Text("STAGEHAND_WORKER_FAILED"),
D::Text("STAGEHAND_CLEANUP_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
