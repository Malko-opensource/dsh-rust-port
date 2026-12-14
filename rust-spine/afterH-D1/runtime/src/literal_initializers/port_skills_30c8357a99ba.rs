#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_WECOM_SKILLS() -> Value {
    const LITERAL: D = D::Object(&[("repository", D::Text("WecomTeam/wecom-cli")),
("commit", D::Text("4c74ff28838d8fba267eaab5179d9d56f9ca61ae")),
("directory", D::Text("skills")),
("exclude", D::Array(&[])),
("license", D::Text("LICENSE")),
("bytes", D::Number(f64::from_bits(0x413ac63e00000000))),
("sha256", D::Text("c75045cc5297d5886c8a7ff01c993a782e50cbd4aa6f6559394b695157d52e10"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
