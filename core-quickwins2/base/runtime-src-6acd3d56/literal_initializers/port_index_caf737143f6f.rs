#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("agents"),
D::Text("sessionProjections")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_TMUX_FIELDS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("#{session_name}"),
D::Text("#{window_index}"),
D::Text("#{window_name}"),
D::Text("#{pane_index}"),
D::Text("#{pane_id}"),
D::Text("#{window_active}"),
D::Text("#{pane_active}"),
D::Text("#{window_layout}")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
