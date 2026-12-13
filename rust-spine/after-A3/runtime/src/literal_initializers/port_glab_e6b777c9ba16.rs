#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_REDIRECTING() -> Value {
    const LITERAL: D = D::Array(&[D::Text("GITLAB_HOST"),
D::Text("GITLAB_URI"),
D::Text("GL_HOST"),
D::Text("GITLAB_API_HOST"),
D::Text("GITLAB_REPO"),
D::Text("GITLAB_GROUP"),
D::Text("GITLAB_HEAD_REPO"),
D::Text("GLAB_REMOTE_ALIAS"),
D::Text("GIT_REMOTE_URL_VAR"),
D::Text("GIT_REMOTE_ALIAS"),
D::Text("REMOTE_ALIAS"),
D::Text("REMOTE_NICKNAME"),
D::Text("GIT_REMOTE_NICKNAME"),
D::Text("GLAB_ENABLE_CI_AUTOLOGIN"),
D::Text("GITLAB_CI")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
