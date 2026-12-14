#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_LIVESHARE_CAPABILITIES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("session-mode"),
D::Text("fork"),
D::Text("acl-subjects"),
D::Text("expiry"),
D::Text("owner-credential"),
D::Text("scoped-rpc-response"),
D::Text("unsupported-frame-refusal"),
D::Text("share-access-state"),
D::Text("actor-credential"),
D::Text("direct-connection")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_LIVESHARE_OWNER_PLATFORMS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("macos"),
D::Text("windows"),
D::Text("linux")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
