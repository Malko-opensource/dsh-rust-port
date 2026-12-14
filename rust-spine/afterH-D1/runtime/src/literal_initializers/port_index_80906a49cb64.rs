#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("web"),
D::Text("deepseekAuth")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONVERSATION_RULE() -> Value {
    const LITERAL: D = D::Object(&[("account", D::Text("account-conversation")),
("api-key", D::Text("official-conversation")),
("other", D::Text("other-conversation"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CAPABILITY() -> Value {
    const LITERAL: D = D::Object(&[("search", D::Object(&[("subject", D::Text("Search")),
("prefix", D::Text("search")),
("path", D::Text("/search"))])),
("fetch", D::Object(&[("subject", D::Text("Fetch")),
("prefix", D::Text("fetch")),
("path", D::Text("/fetch"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
