#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_desktopPackageWorkflows() -> Value {
    const LITERAL: D = D::Object(&[("mac-arm64", D::Text(".github/workflows/macos-package.yml")),
("mac-x64", D::Text(".github/workflows/macos-intel-package.yml")),
("win-x64", D::Text(".github/workflows/windows-package.yml"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
