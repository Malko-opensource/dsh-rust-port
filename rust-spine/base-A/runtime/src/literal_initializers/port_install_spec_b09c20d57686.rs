#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_GIT_SHORTHAND_HOSTS() -> Value {
    const LITERAL: D = D::Object(&[("github", D::Text("github.com")),
("gitlab", D::Text("gitlab.com")),
("bitbucket", D::Text("bitbucket.org")),
("gist", D::Text("gist.github.com"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
