#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_COLLAPSE_TIMINGS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("completion"),
D::Text("next-input")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_FOLDED_REPLIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("all"),
D::Text("final")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_TRANSCRIPT_VIEW_MODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("compact"),
D::Text("standard"),
D::Text("detailed"),
D::Text("verbose")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_PERFORMANCE_USAGE_MODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("compact"),
D::Text("detailed")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
