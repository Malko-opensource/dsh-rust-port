#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_HEADER_REQUIRED() -> Value {
    const LITERAL: D = D::Array(&[D::Text("version"),
D::Text("id"),
D::Text("createdAt"),
D::Text("isSeeded"),
D::Text("delegationDepth")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_HEADER_OPTIONAL() -> Value {
    const LITERAL: D = D::Array(&[D::Text("cwd"),
D::Text("parentSession"),
D::Text("origin"),
D::Text("agentPreset")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_EVENT_REQUIRED() -> Value {
    const LITERAL: D = D::Array(&[D::Text("type"),
D::Text("seq"),
D::Text("time"),
D::Text("data")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SURFACE_OPTIONAL() -> Value {
    const LITERAL: D = D::Array(&[D::Text("ignorable"),
D::Text("sourceEventSeqs"),
D::Text("surfaceOp")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_LOG_OPTIONAL() -> Value {
    const LITERAL: D = D::Array(&[D::Text("ignorable")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
