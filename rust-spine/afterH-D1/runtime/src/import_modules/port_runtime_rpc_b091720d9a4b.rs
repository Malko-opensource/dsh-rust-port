//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_runtime_rpc_b091720d9a4b::C_ClientRuntimeRemoteError as C_ClientRuntimeRemoteError;
pub use crate::error_classes::port_runtime_rpc_b091720d9a4b::ClientRuntimeRemoteError as f_ClientRuntimeRemoteError;
pub use crate::public_types::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeTargetEvent as T_ClientRuntimeTargetEvent;
pub use crate::error_classes::port_runtime_rpc_b091720d9a4b::T_ClientRuntimeRemoteError as T_ClientRuntimeRemoteError;
pub(crate) mod imports {
    pub fn C_INSPECTOR_PROTOCOL_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module")["INSPECTOR_PROTOCOL_VERSION"].clone()
    }
}
