#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_24_T_SessionReferenceSource_f_kind, V0 => "session-reference");
crate::wire_choices!(N_24_T_SessionReferenceSource_f_form, V0 => "recall");
crate::named_wire_record!(N_42_N_24_T_SessionReferenceSource_f_references_item {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "capturedFormatVersion", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_capturedFormatVersion: MaybeMissing<WireNumber>,
    #[serde(rename = "capturedThroughSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_capturedThroughSeq: crate::wire_records::port_types_22a48cfd3f08::T_OptionalSessionSeq,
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
    #[serde(rename = "inputIndex", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inputIndex: WireNumber,
});
crate::named_wire_record!(T_SessionReferenceSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_T_SessionReferenceSource_f_kind,
    #[serde(rename = "form", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_form: N_24_T_SessionReferenceSource_f_form,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "references", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_references: Vec<N_42_N_24_T_SessionReferenceSource_f_references_item>,
});
crate::named_wire_record!(T_SessionReferenceInput {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionReferenceCandidate {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "displayTitle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayTitle: MaybeMissing<WireText>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "sameWorkspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sameWorkspace: bool,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
});
crate::named_wire_record!(T_SessionReferenceMentionCandidate {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "displayTitle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayTitle: MaybeMissing<WireText>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "sameWorkspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sameWorkspace: bool,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "mention", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mention: WireText,
});
crate::wire_choices!(N_28_T_ReferencedConversationItem_f_role, V0 => "user", V1 => "assistant");
crate::named_wire_record!(T_ReferencedConversationItem {
    #[serde(rename = "role", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_role: N_28_T_ReferencedConversationItem_f_role,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
