#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CLI_OPTIONS() -> Value {
    const LITERAL: D = D::Object(&[("sequence", D::Object(&[("type", D::Text("string"))])),
("host", D::Object(&[("type", D::Text("string"))])),
("port", D::Object(&[("type", D::Text("string"))])),
("api-key", D::Object(&[("type", D::Text("string"))])),
("listen-delay-ms", D::Object(&[("type", D::Text("string"))])),
("repeat-last", D::Object(&[("type", D::Text("boolean"))])),
("seed", D::Object(&[("type", D::Text("string"))])),
("random-weights", D::Object(&[("type", D::Text("string"))])),
("success-text", D::Object(&[("type", D::Text("string"))])),
("partial-text", D::Object(&[("type", D::Text("string"))])),
("reasoning-text", D::Object(&[("type", D::Text("string"))])),
("chunk-size", D::Object(&[("type", D::Text("string"))])),
("chunk-delay-ms", D::Object(&[("type", D::Text("string"))])),
("disconnect-delay-ms", D::Object(&[("type", D::Text("string"))])),
("retry-after-ms", D::Object(&[("type", D::Text("string"))])),
("request-id", D::Object(&[("type", D::Text("string"))])),
("tool-name", D::Object(&[("type", D::Text("string"))])),
("tool-arguments", D::Object(&[("type", D::Text("string"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
