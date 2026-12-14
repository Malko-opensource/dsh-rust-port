#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StoredEvent {
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
    #[serde(rename = "message", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_message: MaybeMissing<crate::brands::port_api_56c75594055e::T_ImMessageKey>,
    #[serde(rename = "receivedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_receivedAt: WireNumber,
});
crate::wire_choices!(N_23_N_12_T_StoredChat_f_ref_f_type, V0 => "direct", V1 => "group", V2 => "topic");
crate::named_wire_record!(N_12_T_StoredChat_f_ref {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_12_T_StoredChat_f_ref_f_type,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_StoredChat {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: crate::brands::port_api_56c75594055e::T_ImChatKey,
    #[serde(rename = "bot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bot: WireText,
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: N_12_T_StoredChat_f_ref,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireNumber,
});
