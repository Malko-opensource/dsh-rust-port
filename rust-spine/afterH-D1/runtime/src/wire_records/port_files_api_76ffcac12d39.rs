#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DeepSeekFileObject {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileId,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "filename", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filename: WireText,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_DeepSeekFilePage {
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: Vec<T_DeepSeekFileObject>,
    #[serde(rename = "firstId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_firstId: MaybeMissing<crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileId>,
    #[serde(rename = "lastId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastId: MaybeMissing<crate::brands::port_file_id_e5e57274923b::T_DeepSeekFileId>,
    #[serde(rename = "hasMore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasMore: bool,
});
