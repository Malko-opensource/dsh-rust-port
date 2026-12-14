#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_STATE_EVENTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("MergedEvent"),
D::Text("ClosedEvent"),
D::Text("ReopenedEvent"),
D::Text("ReadyForReviewEvent"),
D::Text("ConvertToDraftEvent"),
D::Text("HeadRefForcePushedEvent"),
D::Text("AutoMergeEnabledEvent"),
D::Text("AutoMergeDisabledEvent")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
