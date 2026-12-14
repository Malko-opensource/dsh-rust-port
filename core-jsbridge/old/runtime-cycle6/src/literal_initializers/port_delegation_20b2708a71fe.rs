#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_planningTools() -> Value {
    const LITERAL: D = D::Array(&[D::Text("timeline_tree"),
D::Text("timeline_tasks"),
D::Text("timeline_pull"),
D::Text("timeline_read"),
D::Text("timeline_reply")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
