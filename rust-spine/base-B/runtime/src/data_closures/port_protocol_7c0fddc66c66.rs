//! Pinned ECMAScript data module. Mutable exports belong to the caller's module realm.
#![allow(non_snake_case, unused_imports)]
use crate::data_values::{Declaration as D, Modules, Value};
pub static DECLARATIONS: crate::data_values::Declarations = &[
    ("UPLOAD_PATH", true, false, D::Units(crate::scalar_declarations::port_protocol_7c0fddc66c66::C_UPLOAD_PATH)),
    ("UPLOAD_ROUTE", true, false, D::Text("api/deepseek-chat-import/archive")),
];
pub fn C_UPLOAD_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/deepseek-chat-import/src/protocol.ts").expect("generated data module")["UPLOAD_PATH"].clone()
}
pub fn C_UPLOAD_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/deepseek-chat-import/src/protocol.ts").expect("generated data module")["UPLOAD_ROUTE"].clone()
}
