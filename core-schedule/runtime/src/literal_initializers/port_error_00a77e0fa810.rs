#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PLUGIN_MARKET_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("PLUGIN_MARKET_INDEX_NOT_FOUND"),
D::Text("PLUGIN_MARKET_INVALID_INDEX_URL"),
D::Text("PLUGIN_MARKET_FETCH_FAILED"),
D::Text("PLUGIN_MARKET_INVALID_INDEX"),
D::Text("PLUGIN_MARKET_PLUGIN_NOT_FOUND"),
D::Text("PLUGIN_MARKET_FAILED")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_REMOTE_CODES() -> Value {
    const LITERAL: D = D::Object(&[("plugin-market/unknown-index", D::Text("PLUGIN_MARKET_INDEX_NOT_FOUND")),
("plugin-market/invalid-index-url", D::Text("PLUGIN_MARKET_INVALID_INDEX_URL")),
("plugin-market/fetch-failed", D::Text("PLUGIN_MARKET_FETCH_FAILED")),
("plugin-market/invalid-index", D::Text("PLUGIN_MARKET_INVALID_INDEX"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
