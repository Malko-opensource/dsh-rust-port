//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_PTC_RUNTIME_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/ptc-runtime/ptc-runtime/src/index.ts", "PTC_RUNTIME_ERROR_CODES", crate::error_classes::port_index_289f2c51b6fd::init_PTC_RUNTIME_ERROR_CODES)
}
pub use crate::error_classes::port_index_289f2c51b6fd::C_PtcRuntimeError as C_PtcRuntimeError;
pub use crate::error_classes::port_index_289f2c51b6fd::PtcRuntimeError as f_PtcRuntimeError;
pub use crate::wire_records::port_types_98187d984ce7::T_PtcBindingErrorClass as T_PtcBindingErrorClass;
pub use crate::wire_records::port_types_98187d984ce7::T_PtcJsonValue as T_PtcJsonValue;
pub use crate::contracts::port_types_98187d984ce7::T_PtcProgramFormat as T_PtcProgramFormat;
pub use crate::wire_records::port_types_98187d984ce7::T_PtcRunFailure as T_PtcRunFailure;
pub use crate::wire_records::port_types_98187d984ce7::T_PtcRunResult as T_PtcRunResult;
pub use crate::wire_records::port_types_98187d984ce7::T_PtcOutput as T_PtcOutput;
pub use crate::wire_records::port_types_98187d984ce7::T_PtcRunSandbox as T_PtcRunSandbox;
pub use crate::contracts::port_index_289f2c51b6fd::T_PtcRuntimeErrorCode as T_PtcRuntimeErrorCode;
pub use crate::error_classes::port_index_289f2c51b6fd::T_PtcRuntimeError as T_PtcRuntimeError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
