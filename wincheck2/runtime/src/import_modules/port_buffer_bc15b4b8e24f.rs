//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_buffer_bc15b4b8e24f::f_maxStatePayloadBytes as f_maxStatePayloadBytes;
pub use crate::wire_records::port_buffer_bc15b4b8e24f::T_InspectorSourceBufferOptions as T_InspectorSourceBufferOptions;
pub(crate) mod imports {
    pub fn C_INSPECTOR_PROTOCOL_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module")["INSPECTOR_PROTOCOL_VERSION"].clone()
    }
}
