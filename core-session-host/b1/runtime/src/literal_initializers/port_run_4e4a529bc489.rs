#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLAUDE_CODE_PERMISSION_MODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("dontAsk"),
D::Text("acceptEdits"),
D::Text("auto"),
D::Text("plan"),
D::Text("bypassPermissions")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SUPPORTED_UNATTENDED_DIALOG_KINDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("refusal_fallback_prompt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
