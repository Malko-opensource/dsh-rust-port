#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_MEDIA_KINDS() -> Value {
    const LITERAL: D = D::Object(&[("img", D::Text("image")),
("file", D::Text("file")),
("audio", D::Text("audio")),
("video", D::Text("video"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_KIND_LABELS() -> Value {
    const LITERAL: D = D::Object(&[("image", D::Text("图片")),
("file", D::Text("文件")),
("audio", D::Text("语音")),
("video", D::Text("视频"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_IMAGE_MEDIA_TYPES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("image/png"),
D::Text("image/jpeg"),
D::Text("image/webp"),
D::Text("image/gif")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PNG() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0x4061200000000000)),
D::Number(f64::from_bits(0x4054000000000000)),
D::Number(f64::from_bits(0x4053800000000000)),
D::Number(f64::from_bits(0x4051c00000000000)),
D::Number(f64::from_bits(0x402a000000000000)),
D::Number(f64::from_bits(0x4024000000000000)),
D::Number(f64::from_bits(0x403a000000000000)),
D::Number(f64::from_bits(0x4024000000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_JPEG() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0x406fe00000000000)),
D::Number(f64::from_bits(0x406b000000000000)),
D::Number(f64::from_bits(0x406fe00000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
