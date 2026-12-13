#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SKILL_NAMES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("office")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PYTHON_ENVIRONMENT_SECTIONS() -> Value {
    const LITERAL: D = D::Object(&[("workspace-dependencies", D::Text("Follow an explicit user or applicable AGENTS.md requirement for a Python environment. Otherwise call `load_workspace_dependencies` and run scripts with its Python executable and bundled libraries. Do not install packages or search for a system Python for the default workflow. If the tool is unavailable, use an already configured environment and report a missing dependency only when it prevents the requested operation.")),
("user", D::Text("Follow an explicit user or applicable AGENTS.md requirement for a Python environment. Otherwise use the project's or user's existing Python, such as `python3` or `python` on PATH. Before the first script, check that this Python can import the libraries the workflow needs. If Python or a library is missing, tell the user which packages to install; do not install packages into a global environment without the user's agreement."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("skills")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
