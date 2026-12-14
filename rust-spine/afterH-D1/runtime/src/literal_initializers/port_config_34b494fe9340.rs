#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_POLICY_CONFIG_KEYS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("thresholdRatio"),
D::Text("headroomTokens"),
D::Text("retainRatio"),
D::Text("retainTokens"),
D::Text("summarizationProvider"),
D::Text("summarizationModel"),
D::Text("maxTokens"),
D::Text("compactionRetries"),
D::Text("maxOverflowRetries")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
