//! Pinned ECMAScript data module. Mutable exports belong to the caller's module realm.
#![allow(non_snake_case, unused_imports)]
use crate::data_values::{Declaration as D, Modules, Value};
pub static DECLARATIONS: crate::data_values::Declarations = &[
    ("FILE_UPLOAD_PATH", true, false, D::Units(crate::scalar_declarations::port_protocol_9b18106d5d5a::C_FILE_UPLOAD_PATH)),
    ("FILE_UPLOAD_ROUTE", true, false, D::Text("api/session/uploadFileBinary")),
];
pub fn C_FILE_UPLOAD_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/client/file-upload/src/protocol.ts").expect("generated data module")["FILE_UPLOAD_PATH"].clone()
}
pub fn C_FILE_UPLOAD_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/client/file-upload/src/protocol.ts").expect("generated data module")["FILE_UPLOAD_ROUTE"].clone()
}
