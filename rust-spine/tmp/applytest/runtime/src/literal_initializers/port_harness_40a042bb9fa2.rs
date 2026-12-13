#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REPLAY_CREDENTIAL_ENV() -> Value {
    const LITERAL: D = D::Object(&[("DEEPSEEK_API_KEY", D::Text("snapshot-replay-key"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
