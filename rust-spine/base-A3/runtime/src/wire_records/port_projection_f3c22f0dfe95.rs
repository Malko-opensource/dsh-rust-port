#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReferencedSessionData {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: Nullable<WireText>,
    #[serde(rename = "capturedThroughSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_capturedThroughSeq: crate::wire_records::port_types_22a48cfd3f08::T_OptionalSessionSeq,
    #[serde(rename = "conversation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_conversation: Vec<crate::wire_records::port_types_64d3297c008e::T_ReferencedConversationItem>,
});
crate::named_wire_record!(T_ReferenceRetentionStats {
    #[serde(rename = "compacted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compacted: bool,
    #[serde(rename = "originalMessages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_originalMessages: WireNumber,
    #[serde(rename = "retainedMessages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retainedMessages: WireNumber,
    #[serde(rename = "omittedMessages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omittedMessages: WireNumber,
    #[serde(rename = "omittedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omittedBytes: WireNumber,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
