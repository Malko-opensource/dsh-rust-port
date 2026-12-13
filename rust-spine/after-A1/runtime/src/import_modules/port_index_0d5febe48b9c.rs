//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_0d5febe48b9c::C_name as C_name;
pub use crate::wire_records::port_index_0d5febe48b9c::T_Config as T_Config;
pub use crate::data_closures::port_shared_dcfce0abdf7f::T_OpenInAppAppsPayload as T_OpenInAppAppsPayload;
pub use crate::data_closures::port_shared_dcfce0abdf7f::T_OpenInAppOpenPayload as T_OpenInAppOpenPayload;
pub(crate) mod imports {
    pub fn C_internals(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/host/open-in-app/src/internals.ts").expect("generated module")["internals"].clone()
    }
    pub use crate::data_closures::port_shared_dcfce0abdf7f::C_OPEN_IN_APP_APPS_PATH as C_OPEN_IN_APP_APPS_PATH;
    pub use crate::data_closures::port_shared_dcfce0abdf7f::C_OPEN_IN_APP_ICON_PREFIX_PATH as C_OPEN_IN_APP_ICON_PREFIX_PATH;
    pub use crate::data_closures::port_shared_dcfce0abdf7f::C_OPEN_IN_APP_OPEN_PATH as C_OPEN_IN_APP_OPEN_PATH;
}
