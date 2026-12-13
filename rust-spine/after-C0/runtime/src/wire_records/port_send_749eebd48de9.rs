#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_15_T_StoredReceipt_f_status, V0 => "pending", V1 => "confirmed", V2 => "failed", V3 => "uncertain", V4 => "partial");
crate::named_wire_record!(T_StoredReceipt {
    #[serde(rename = "chat", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_chat: crate::brands::port_api_56c75594055e::T_ImChatKey,
    #[serde(rename = "session", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_session: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_15_T_StoredReceipt_f_status,
    #[serde(rename = "message", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_message: MaybeMissing<crate::brands::port_api_56c75594055e::T_ImMessageKey>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
});
