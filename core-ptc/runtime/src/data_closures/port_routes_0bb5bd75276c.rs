//! Pinned ECMAScript data module. Mutable exports belong to the caller's module realm.
#![allow(non_snake_case, unused_imports)]
use crate::data_values::{Declaration as D, Modules, Value};
pub static DECLARATIONS: crate::data_values::Declarations = &[
    ("SESSION_LOG_EXPORT_PATH", true, false, D::Units(crate::scalar_declarations::port_routes_0bb5bd75276c::C_SESSION_LOG_EXPORT_PATH)),
    ("SESSION_LOG_EXPORT_ROUTE", true, false, D::Text("api/session.export")),
    ("SESSION_MARKDOWN_EXPORT_PATH", true, false, D::Units(crate::scalar_declarations::port_routes_0bb5bd75276c::C_SESSION_MARKDOWN_EXPORT_PATH)),
    ("SESSION_MARKDOWN_EXPORT_ROUTE", true, false, D::Text("api/session.markdown")),
];
pub fn C_SESSION_LOG_EXPORT_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/session-query/session-log-export/src/routes.ts").expect("generated data module")["SESSION_LOG_EXPORT_PATH"].clone()
}
pub fn C_SESSION_LOG_EXPORT_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/session-query/session-log-export/src/routes.ts").expect("generated data module")["SESSION_LOG_EXPORT_ROUTE"].clone()
}
pub fn C_SESSION_MARKDOWN_EXPORT_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/session-query/session-log-export/src/routes.ts").expect("generated data module")["SESSION_MARKDOWN_EXPORT_PATH"].clone()
}
pub fn C_SESSION_MARKDOWN_EXPORT_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/session-query/session-log-export/src/routes.ts").expect("generated data module")["SESSION_MARKDOWN_EXPORT_ROUTE"].clone()
}
