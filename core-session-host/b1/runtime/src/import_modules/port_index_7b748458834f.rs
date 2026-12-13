//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_DSH_ENV_PREFIX(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/subprocess/subprocess/src/types.ts").expect("generated module")["DSH_ENV_PREFIX"].clone()
}
pub fn C_SUBPROCESS_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/subprocess/subprocess/src/error.ts", "SUBPROCESS_ERROR_CODES", crate::error_classes::port_error_5a8eced668db::init_SUBPROCESS_ERROR_CODES)
}
pub use crate::error_classes::port_error_5a8eced668db::C_SubprocessError as C_SubprocessError;
pub use crate::error_classes::port_error_5a8eced668db::SubprocessError as f_SubprocessError;
pub use crate::error_classes::port_error_5a8eced668db::C_SubprocessExecutableNotFoundError as C_SubprocessExecutableNotFoundError;
pub use crate::error_classes::port_error_5a8eced668db::SubprocessExecutableNotFoundError as f_SubprocessExecutableNotFoundError;
pub use crate::error_classes::port_error_5a8eced668db::T_SubprocessError as T_SubprocessError;
pub use crate::error_classes::port_error_5a8eced668db::T_SubprocessExecutableNotFoundError as T_SubprocessExecutableNotFoundError;
pub use crate::contracts::port_error_5a8eced668db::T_SubprocessErrorCode as T_SubprocessErrorCode;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_CollectedOutput as T_CollectedOutput;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessCollect as T_SubprocessCollect;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessOutputMode as T_SubprocessOutputMode;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessOutputRead as T_SubprocessOutputRead;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessStdinMode as T_SubprocessStdinMode;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessStdio as T_SubprocessStdio;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessTerminalForeground as T_SubprocessTerminalForeground;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessTerminalActivity as T_SubprocessTerminalActivity;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessTerminalEnvironment as T_SubprocessTerminalEnvironment;
pub use crate::contracts::port_types_f5a9ad9efdcf::T_SubprocessTerminalSignal as T_SubprocessTerminalSignal;
pub(crate) mod imports {
    pub fn C_DSH_ENV_PREFIX(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/subprocess/subprocess/src/types.ts").expect("generated module")["DSH_ENV_PREFIX"].clone()
    }
}
