#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_GLOB_VCS_EXCLUDES() -> Value {
    const LITERAL: D = D::Array(&[D::Text(".git"),
D::Text(".svn"),
D::Text(".hg"),
D::Text(".bzr"),
D::Text(".jj"),
D::Text(".sl")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
