#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LINUX_CHOOSER_BINARIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("zenity"),
D::Text("kdialog")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
