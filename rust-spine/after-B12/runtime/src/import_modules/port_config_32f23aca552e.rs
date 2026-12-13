//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_config_32f23aca552e::C_PUBLIC_BASE_URL as C_PUBLIC_BASE_URL;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub fn C_DEFAULT_MODELS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/models.ts").expect("generated module")["DEFAULT_MODELS"].clone()
    }
    pub fn C_MAX_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_IMAGE_BYTES"].clone()
    }
    pub fn C_MAX_FILE_UPLOAD_CONCURRENCY(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_FILE_UPLOAD_CONCURRENCY"].clone()
    }
    pub fn C_MAX_FILE_UPLOAD_RETRIES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_FILE_UPLOAD_RETRIES"].clone()
    }
    pub fn C_DEFAULT_FILE_UPLOAD_RETRY_DELAY_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_UPLOAD_RETRY_DELAY_MS"].clone()
    }
    pub fn C_DEFAULT_STREAM_IDLE_TIMEOUT_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_STREAM_IDLE_TIMEOUT_MS"].clone()
    }
    pub fn C_DEFAULT_CONTEXT_WINDOW(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_CONTEXT_WINDOW"].clone()
    }
    pub fn C_DEFAULT_MAX_TOKENS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_MAX_TOKENS"].clone()
    }
    pub fn C_DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES"].clone()
    }
    pub fn C_DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM"].clone()
    }
    pub fn C_DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM"].clone()
    }
    pub fn C_DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM"].clone()
    }
    pub fn C_DEFAULT_FILE_EXPIRY_SECONDS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_EXPIRY_SECONDS"].clone()
    }
    pub fn C_DEFAULT_FILE_REFRESH_MARGIN_SECONDS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_REFRESH_MARGIN_SECONDS"].clone()
    }
    pub fn C_DEFAULT_FILE_QUOTA_CLEANUP_BATCH(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_QUOTA_CLEANUP_BATCH"].clone()
    }
    pub fn C_DEFAULT_FILES_API_TIMEOUT_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILES_API_TIMEOUT_MS"].clone()
    }
}
