//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_rpc_281661bc77ae::C_InspectorQueryRemoteError as C_InspectorQueryRemoteError;
pub use crate::error_classes::port_rpc_281661bc77ae::InspectorQueryRemoteError as f_InspectorQueryRemoteError;
pub use crate::wire_records::port_rpc_281661bc77ae::T_InspectorQueryConnectionOptions as T_InspectorQueryConnectionOptions;
pub use crate::error_classes::port_rpc_281661bc77ae::T_InspectorQueryRemoteError as T_InspectorQueryRemoteError;
pub(crate) mod imports {
    pub fn C_INSPECTOR_PROTOCOL_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module")["INSPECTOR_PROTOCOL_VERSION"].clone()
    }
}
