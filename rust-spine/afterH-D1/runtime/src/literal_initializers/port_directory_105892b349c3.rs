#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PLATFORM_EXECUTABLES() -> Value {
    const LITERAL: D = D::Object(&[("darwin-arm64", D::Text("tmeet-macOS-AppleSilicon")),
("darwin-x64", D::Text("tmeet-macOS-Intel")),
("linux-arm64", D::Text("tmeet-Linux-ARM64")),
("linux-x64", D::Text("tmeet-Linux-x86_64")),
("win32-x64", D::Text("tmeet-Windows-x86_64.exe"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
