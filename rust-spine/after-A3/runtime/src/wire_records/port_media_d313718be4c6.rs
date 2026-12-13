#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ImMediaKind, V0 => "image", V1 => "file", V2 => "audio", V3 => "video");
crate::named_wire_record!(T_ImMediaRef {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: crate::brands::port_api_56c75594055e::T_ImMessageKey,
    #[serde(rename = "chat", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_chat: crate::brands::port_api_56c75594055e::T_ImChatKey,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "index", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_index: WireNumber,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: T_ImMediaKind,
    #[serde(rename = "src", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_src: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "mime", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mime: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImMediaItem {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: T_ImMediaRef,
    #[serde(rename = "image", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_image: MaybeMissing<crate::wire_records::port_types_bc0471a62bde::T_ImageBlock>,
    #[serde(rename = "file", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_file: MaybeMissing<crate::wire_records::port_types_bc0471a62bde::T_FileBlock>,
    #[serde(rename = "mime", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mime: MaybeMissing<WireText>,
    #[serde(rename = "bytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bytes: MaybeMissing<WireNumber>,
    #[serde(rename = "skipped", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_skipped: MaybeMissing<WireText>,
});
