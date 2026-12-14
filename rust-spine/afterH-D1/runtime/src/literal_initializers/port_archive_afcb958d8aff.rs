#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_MEDIA_TYPE_EXTENSIONS() -> Value {
    const LITERAL: D = D::Object(&[("image/png", D::Text("png")),
("image/jpeg", D::Text("jpg")),
("image/webp", D::Text("webp")),
("image/gif", D::Text("gif"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
