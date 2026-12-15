#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_IMAGE_MEDIA_TYPES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("image/png"),
D::Text("image/jpeg"),
D::Text("image/webp"),
D::Text("image/gif")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
