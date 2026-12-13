#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DeepSeekFilePolicy {
    #[serde(rename = "expiresAfterSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expiresAfterSeconds: WireNumber,
    #[serde(rename = "refreshMarginSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_refreshMarginSeconds: WireNumber,
    #[serde(rename = "quotaCleanupBatch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_quotaCleanupBatch: WireNumber,
    #[serde(rename = "uploadConcurrency", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uploadConcurrency: WireNumber,
    #[serde(rename = "uploadTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uploadTimeoutMs: WireNumber,
    #[serde(rename = "uploadMaxRetries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uploadMaxRetries: WireNumber,
    #[serde(rename = "uploadRetryDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uploadRetryDelayMs: WireNumber,
});
crate::named_wire_record!(T_DeepSeekFileConnection {
    #[serde(rename = "baseURL", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseURL: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: crate::wire::WireMap<WireText>,
});
crate::named_wire_record!(T_DeepSeekFileReference {
    #[serde(rename = "record", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_record: crate::wire_records::port_upload_index_b73d4f8b1fec::T_DeepSeekUploadRecord,
    #[serde(rename = "uploaded", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uploaded: bool,
});
