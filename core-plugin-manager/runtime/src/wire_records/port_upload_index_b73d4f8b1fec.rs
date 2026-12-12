#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DeepSeekUploadRecord {
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileScope,
    #[serde(rename = "attachmentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    #[serde(rename = "variantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_variantId: crate::brands::port_brand_1514b74e0f86::T_ImageVariantId,
    #[serde(rename = "fileId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fileId: crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileId,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "expiresAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expiresAt: WireNumber,
});
crate::named_wire_record!(T_UploadIndexCommit {
    #[serde(rename = "record", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_record: T_DeepSeekUploadRecord,
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: bool,
});
