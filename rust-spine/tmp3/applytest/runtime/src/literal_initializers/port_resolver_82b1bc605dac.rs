#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_APP_PATHS_ROOTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths"),
D::Text("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_UNINSTALL_ROOTS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
D::Text("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
D::Text("HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
