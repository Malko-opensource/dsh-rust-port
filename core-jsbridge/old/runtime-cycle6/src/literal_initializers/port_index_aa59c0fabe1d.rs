#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("cmdlineArgs"),
D::Text("appReady"),
D::Text("appExit"),
D::Text("profileContext"),
D::Text("agents"),
D::Text("agentPresets"),
D::Text("tools"),
D::Text("systemPrompt"),
D::Text("attachments")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
