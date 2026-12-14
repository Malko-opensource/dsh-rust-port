//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_config_32f23aca552e::C_PUBLIC_BASE_URL as C_PUBLIC_BASE_URL;
pub fn C_DEFAULT_CONTEXT_WINDOW(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_CONTEXT_WINDOW"].clone()
}
pub fn C_DEFAULT_FILE_EXPIRY_SECONDS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_EXPIRY_SECONDS"].clone()
}
pub fn C_DEFAULT_FILE_QUOTA_CLEANUP_BATCH(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_QUOTA_CLEANUP_BATCH"].clone()
}
pub fn C_DEFAULT_FILE_REFRESH_MARGIN_SECONDS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILE_REFRESH_MARGIN_SECONDS"].clone()
}
pub fn C_DEFAULT_FILES_API_TIMEOUT_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_FILES_API_TIMEOUT_MS"].clone()
}
pub fn C_DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM"].clone()
}
pub fn C_DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM"].clone()
}
pub fn C_DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM"].clone()
}
pub fn C_DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES"].clone()
}
pub fn C_DEFAULT_MAX_TOKENS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_MAX_TOKENS"].clone()
}
pub fn C_DEFAULT_STREAM_IDLE_TIMEOUT_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["DEFAULT_STREAM_IDLE_TIMEOUT_MS"].clone()
}
pub fn C_MAX_IMAGE_BYTES(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/llm/llm-deepseek/src/defaults.ts").expect("generated module")["MAX_IMAGE_BYTES"].clone()
}
pub use crate::scalar_declarations::port_files_api_76ffcac12d39::C_MAX_FILE_EXPIRY_SECONDS as C_MAX_FILE_EXPIRY_SECONDS;
pub use crate::scalar_declarations::port_files_api_76ffcac12d39::C_MAX_FILE_UPLOAD_BYTES as C_MAX_FILE_UPLOAD_BYTES;
pub use crate::scalar_declarations::port_files_api_76ffcac12d39::C_MAX_STORED_FILE_BYTES as C_MAX_STORED_FILE_BYTES;
pub use crate::scalar_declarations::port_files_api_76ffcac12d39::C_MAX_STORED_FILE_COUNT as C_MAX_STORED_FILE_COUNT;
pub use crate::scalar_declarations::port_files_api_76ffcac12d39::C_MIN_FILE_EXPIRY_SECONDS as C_MIN_FILE_EXPIRY_SECONDS;
pub use crate::brands::port_file_id_e5e57274923b::f_DeepSeekFileId as f_DeepSeekFileId;
pub use crate::scalar_declarations::port_listing_f9e2bc4fd4c8::C_LISTING_TIMEOUT as C_LISTING_TIMEOUT;
pub use crate::scalar_declarations::port_listing_config_347d0afdc454::C_DEFAULT_MODELS_MAX_AGE_MS as C_DEFAULT_MODELS_MAX_AGE_MS;
pub use crate::scalar_declarations::port_listing_config_347d0afdc454::C_DEFAULT_MODELS_TIMEOUT_MS as C_DEFAULT_MODELS_TIMEOUT_MS;
pub use crate::wire_records::port_file_store_cf0a5de631d8::T_DeepSeekFileConnection as T_DeepSeekFileConnection;
pub use crate::wire_records::port_file_store_cf0a5de631d8::T_DeepSeekFilePolicy as T_DeepSeekFilePolicy;
pub use crate::wire_records::port_file_store_cf0a5de631d8::T_DeepSeekFileReference as T_DeepSeekFileReference;
pub use crate::wire_records::port_files_api_76ffcac12d39::T_DeepSeekFileObject as T_DeepSeekFileObject;
pub use crate::wire_records::port_files_api_76ffcac12d39::T_DeepSeekFilePage as T_DeepSeekFilePage;
pub use crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileId as T_DeepSeekFileId;
pub use crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileId as T_DeepSeekFileIdType;
pub use crate::wire_records::port_upload_index_b73d4f8b1fec::T_DeepSeekUploadRecord as T_DeepSeekUploadRecord;
pub use crate::wire_records::port_types_cdd9dd5fea45::T_RequestDefaults as T_RequestDefaults;
pub use crate::wire_records::port_listing_f9e2bc4fd4c8::T_ClientRequirement as T_ClientRequirement;
pub use crate::public_types::port_listing_f9e2bc4fd4c8::T_ListedBadge as T_ListedBadge;
pub use crate::wire_records::port_listing_config_347d0afdc454::T_ListingSettings as T_ListingSettings;
pub use crate::wire_records::port_listing_config_347d0afdc454::T_ListingTiming as T_ListingTiming;
pub use crate::wire_records::port_listing_config_347d0afdc454::T_ModelListingOptions as T_ModelListingOptions;
pub use crate::wire_records::port_listed_catalog_aa29570d7e21::T_CatalogRefusal as T_CatalogRefusal;
