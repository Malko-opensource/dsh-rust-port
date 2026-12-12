#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FALLBACK_SHELLS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("/bin/zsh"),
D::Text("/bin/bash"),
D::Text("/bin/sh")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PROBE_ENVIRONMENT() -> Value {
    const LITERAL: D = D::Object(&[("DISABLE_AUTO_UPDATE", D::Text("true")),
("ZSH_TMUX_AUTOSTARTED", D::Text("true")),
("ZSH_TMUX_AUTOSTART", D::Text("false"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_LAUNCHER_OWNED_PREFIXES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("DSH_"),
D::Text("ELECTRON_")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
