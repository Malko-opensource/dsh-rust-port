#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("fs"),
D::Text("workingDirectory"),
D::Text("agents")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_IMAGE_MEDIA_TYPES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("image/png"),
D::Text("image/jpeg"),
D::Text("image/webp")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_MISSING_FONTS_SCHEMA() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("array")),
("required", D::Bool(true)),
("items", D::Object(&[("type", D::Text("string"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RENDERERS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("libreoffice"),
D::Text("poppler")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DOCUMENT_TOOL_NAMES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("document_render"),
D::Text("document_convert"),
D::Text("document_recalculate")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
