#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_chatParameter() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("string")),
("description", D::Text("Chat key (bot|chatId) or bare chat id; omit to use your home chat."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_errorValue() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("status", D::Object(&[("type", D::Text("string")),
("const", D::Text("error")),
("required", D::Bool(true))])),
("code", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("description", D::Text("ImError code: configuration, ownership, access, unavailable, capacity, persistence or conflict."))])),
("message", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_mentionValue() -> Value {
    const LITERAL: D = D::Object(&[("type", D::Text("object")),
("additionalProperties", D::Bool(false)),
("properties", D::Object(&[("id", D::Object(&[("type", D::Text("string")),
("required", D::Bool(true)),
("description", D::Text("Platform user id the mention addresses."))])),
("name", D::Object(&[("type", D::Text("string")),
("description", D::Text("Display name the platform showed for it."))]))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
