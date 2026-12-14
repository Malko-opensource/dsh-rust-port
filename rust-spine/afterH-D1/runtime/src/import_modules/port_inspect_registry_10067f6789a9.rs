//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_INSPECT_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/extensions/cordis-host-runner/src/inspect-registry.ts", "INSPECT_ERROR_CODES", crate::error_classes::port_inspect_registry_10067f6789a9::init_INSPECT_ERROR_CODES)
}
pub use crate::error_classes::port_inspect_registry_10067f6789a9::C_InspectError as C_InspectError;
pub use crate::error_classes::port_inspect_registry_10067f6789a9::InspectError as f_InspectError;
pub use crate::contracts::port_inspect_registry_10067f6789a9::T_InspectErrorCode as T_InspectErrorCode;
pub use crate::error_classes::port_inspect_registry_10067f6789a9::T_InspectError as T_InspectError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
