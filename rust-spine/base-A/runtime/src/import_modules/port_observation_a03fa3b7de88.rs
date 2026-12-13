//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_INSPECTOR_PROTOCOL_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module")["INSPECTOR_PROTOCOL_VERSION"].clone()
}
pub use crate::contracts::port_observation_a03fa3b7de88::T_InspectorSourceKind as T_InspectorSourceKind;
pub use crate::wire_records::port_observation_a03fa3b7de88::T_InspectorSourceCapability as T_InspectorSourceCapability;
pub use crate::wire_records::port_observation_a03fa3b7de88::T_InspectorRecordInput as T_InspectorRecordInput;
pub use crate::public_types::port_observation_a03fa3b7de88::T_SourceToWorkerFrame as T_SourceToWorkerFrame;
pub use crate::public_types::port_observation_a03fa3b7de88::T_WorkerToSourceFrame as T_WorkerToSourceFrame;
pub(crate) mod imports {
    pub fn C_INSPECTOR_PROTOCOL_VERSION(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/inspector/src/shared/bridge/version.ts").expect("generated module")["INSPECTOR_PROTOCOL_VERSION"].clone()
    }
}
