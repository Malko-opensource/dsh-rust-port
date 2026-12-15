#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_DWS_RELEASE() -> Value {
    const LITERAL: D = D::Object(&[("version", D::Text("1.0.64")),
("archives", D::Object(&[("darwin-arm64", D::Object(&[("name", D::Text("dws-darwin-arm64.tar.gz")),
("bytes", D::Number(f64::from_bits(0x416f272ce0000000))),
("sha256", D::Text("6a33ac7573343ba1cfb26ef126cfa1bdd17e126ddfdff49e450bae336107da23"))])),
("darwin-x64", D::Object(&[("name", D::Text("dws-darwin-amd64.tar.gz")),
("bytes", D::Number(f64::from_bits(0x4171279980000000))),
("sha256", D::Text("c3c7cde614012ef217debaeb80b42857b0f49e2227bfd8d88718c7aff8718e26"))])),
("linux-arm64", D::Object(&[("name", D::Text("dws-linux-arm64.tar.gz")),
("bytes", D::Number(f64::from_bits(0x4170d61500000000))),
("sha256", D::Text("351504a475b60c51a7b4abeb1a79f4e8de8b2ce1f06f97e0a5791a996bfe29a9"))])),
("linux-x64", D::Object(&[("name", D::Text("dws-linux-amd64.tar.gz")),
("bytes", D::Number(f64::from_bits(0x4171efbc20000000))),
("sha256", D::Text("68fd68effdb05c4f7af5771dfc7bf6c10d97d219b3fb992dc99165b198fddb32"))])),
("win32-x64", D::Object(&[("name", D::Text("dws-windows-amd64.zip")),
("bytes", D::Number(f64::from_bits(0x4173819490000000))),
("sha256", D::Text("c037bd1a66d50d8427b446ae479e60b8548600f0b5296c0d90d97c8ab898bdd6"))]))])),
("skills", D::Object(&[("name", D::Text("dws-skills.zip")),
("bytes", D::Number(f64::from_bits(0x4148e11380000000))),
("sha256", D::Text("106999fc60c713aabbcf67fc183553d62feae210bf650a148ed38670468389de"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
