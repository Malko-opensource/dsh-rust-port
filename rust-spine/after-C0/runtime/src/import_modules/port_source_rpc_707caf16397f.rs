//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_source_rpc_707caf16397f::C_ClientSourceRemoteError as C_ClientSourceRemoteError;
pub use crate::error_classes::port_source_rpc_707caf16397f::ClientSourceRemoteError as f_ClientSourceRemoteError;
pub use crate::error_classes::port_source_rpc_707caf16397f::T_ClientSourceRemoteError as T_ClientSourceRemoteError;
pub(crate) mod imports {
    pub fn C_INSPECTOR_PROTOCOL_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module")["INSPECTOR_PROTOCOL_VERSION"].clone()
    }
}
