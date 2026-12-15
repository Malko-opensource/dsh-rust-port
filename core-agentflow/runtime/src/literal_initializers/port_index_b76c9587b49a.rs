#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("webServer"),
D::Text("connection"),
D::Text("loader")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_BACKEND_PACKAGES() -> Value {
    const LITERAL: D = D::Object(&[("native", D::Text("@deepseek-ai/dsh-host-directory-picker-native")),
("browse", D::Text("@deepseek-ai/dsh-host-directory-picker-browse"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_SURFACE_PACKAGES() -> Value {
    const LITERAL: D = D::Object(&[("native", D::Text("@deepseek-ai/dsh-client-ui-directory-picker-native")),
("browse", D::Text("@deepseek-ai/dsh-client-ui-directory-picker-browse"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
