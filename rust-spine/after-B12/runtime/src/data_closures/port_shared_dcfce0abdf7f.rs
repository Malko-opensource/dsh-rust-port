//! Pinned ECMAScript data module. Mutable exports belong to the caller's module realm.
#![allow(non_snake_case, unused_imports)]
use crate::data_values::{Declaration as D, Modules, Value};
pub static DECLARATIONS: crate::data_values::Declarations = &[
    ("OPEN_IN_APP_APPS_PATH", true, false, D::Units(crate::scalar_declarations::port_shared_dcfce0abdf7f::C_OPEN_IN_APP_APPS_PATH)),
    ("OPEN_IN_APP_APPS_ROUTE", true, false, D::Text("open-in-app/apps")),
    ("OPEN_IN_APP_ICON_PREFIX_PATH", true, false, D::Units(crate::scalar_declarations::port_shared_dcfce0abdf7f::C_OPEN_IN_APP_ICON_PREFIX_PATH)),
    ("OPEN_IN_APP_ICON_PREFIX_ROUTE", true, false, D::Text("open-in-app/icon")),
    ("OPEN_IN_APP_OPEN_PATH", true, false, D::Units(crate::scalar_declarations::port_shared_dcfce0abdf7f::C_OPEN_IN_APP_OPEN_PATH)),
    ("OPEN_IN_APP_OPEN_ROUTE", true, false, D::Text("open-in-app/open")),
];
pub fn C_OPEN_IN_APP_APPS_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/host/open-in-app/src/shared.ts").expect("generated data module")["OPEN_IN_APP_APPS_PATH"].clone()
}
pub fn C_OPEN_IN_APP_APPS_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/host/open-in-app/src/shared.ts").expect("generated data module")["OPEN_IN_APP_APPS_ROUTE"].clone()
}
pub fn C_OPEN_IN_APP_ICON_PREFIX_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/host/open-in-app/src/shared.ts").expect("generated data module")["OPEN_IN_APP_ICON_PREFIX_PATH"].clone()
}
pub fn C_OPEN_IN_APP_ICON_PREFIX_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/host/open-in-app/src/shared.ts").expect("generated data module")["OPEN_IN_APP_ICON_PREFIX_ROUTE"].clone()
}
pub fn C_OPEN_IN_APP_OPEN_PATH(realm: &mut Modules) -> Value {
    realm.load("packages/host/open-in-app/src/shared.ts").expect("generated data module")["OPEN_IN_APP_OPEN_PATH"].clone()
}
pub fn C_OPEN_IN_APP_OPEN_ROUTE(realm: &mut Modules) -> Value {
    realm.load("packages/host/open-in-app/src/shared.ts").expect("generated data module")["OPEN_IN_APP_OPEN_ROUTE"].clone()
}
pub use crate::wire_records::port_shared_dcfce0abdf7f::T_OpenInAppAppsPayload as T_OpenInAppAppsPayload;
pub use crate::wire_records::port_shared_dcfce0abdf7f::T_OpenInAppOpenPayload as T_OpenInAppOpenPayload;
