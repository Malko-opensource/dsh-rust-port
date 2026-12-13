#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_WORKSPACE_SCAN_ROOTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("vendor"),
D::Text("packages"),
D::Text("native/system/packages"),
D::Text("apps")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PREVIEW_MOCK_ROW() -> Value {
    const LITERAL: D = D::Object(&[("id", D::Text("llm-mock")),
("name", D::Text("@deepseek-ai/dsh-llm-mock")),
("config", D::Object(&[("reply", D::Text("Mock model reply\u{a}\u{a}This Preview starts on a mock model that needs no API key. To chat with a real model, add an API key in Settings → Models, then select its model."))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PREVIEW_ENTRY_CONFIG() -> Value {
    const LITERAL: D = D::Object(&[("agent-default-model", D::Object(&[("provider", D::Text("mock")),
("model", D::Text("mock"))])),
("ui-settings-models", D::Object(&[("credentialOnboarding", D::Bool(false))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
