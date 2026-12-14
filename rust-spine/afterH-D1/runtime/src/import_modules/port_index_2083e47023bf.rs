//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_ERROR_INSUFFICIENT_BUFFER(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/subprocess/win32-process/src/abi.ts").expect("generated module")["ERROR_INSUFFICIENT_BUFFER"].clone()
}
pub use crate::scalar_declarations::port_errors_da5039882d8f::C_WIN32_ERROR as C_WIN32_ERROR;
pub use crate::wire_records::port_process_efec350b071e::T_CurrentTokenStdioFileDescriptors as T_CurrentTokenStdioFileDescriptors;
pub use crate::wire_records::port_process_efec350b071e::T_CurrentTokenProcessSpawnOptions as T_CurrentTokenProcessSpawnOptions;
