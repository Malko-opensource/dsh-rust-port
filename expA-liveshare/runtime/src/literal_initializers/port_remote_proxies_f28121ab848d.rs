#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SELF_MOUNTED_NAMESPACES() -> Value {
    const LITERAL: D = D::Object(&[("pluginEvents", D::Text("@deepseek-ai/dsh-client-hmr")),
("remoteConnection", D::Text("@deepseek-ai/dsh-client-remote-connection"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
