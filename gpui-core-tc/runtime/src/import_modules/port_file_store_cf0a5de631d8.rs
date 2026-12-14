//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_MAX_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_IMAGE_BYTES"].clone()
}
pub use crate::scalar_declarations::port_file_store_cf0a5de631d8::C_FILES_API_TIMEOUT as C_FILES_API_TIMEOUT;
pub use crate::wire_records::port_file_store_cf0a5de631d8::T_DeepSeekFilePolicy as T_DeepSeekFilePolicy;
pub use crate::wire_records::port_file_store_cf0a5de631d8::T_DeepSeekFileConnection as T_DeepSeekFileConnection;
pub use crate::wire_records::port_file_store_cf0a5de631d8::T_DeepSeekFileReference as T_DeepSeekFileReference;
pub(crate) mod imports {
    pub fn C_MAX_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_IMAGE_BYTES"].clone()
    }
}
