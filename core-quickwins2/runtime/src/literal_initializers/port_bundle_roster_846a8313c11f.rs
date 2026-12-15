#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_WEB_PROFILE_BUNDLES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("@deepseek-ai/dsh-base"),
D::Text("@deepseek-ai/dsh-web-app")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_webProfileServices() -> Value {
    const LITERAL: D = D::Object(&[("profileContext", D::Object(&[("name", D::Text("web"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
