#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_22_T_StoredCommandReceipt_f_status, V0 => "pending", V1 => "done");
crate::named_wire_record!(T_StoredCommandReceipt {
    #[serde(rename = "status", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_status: MaybeMissing<N_22_T_StoredCommandReceipt_f_status>,
    #[serde(rename = "reply", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reply: WireText,
    #[serde(rename = "sessions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessions: MaybeMissing<Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>>,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
});
