#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ImReadInput {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImHistoryInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "before", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_before: MaybeMissing<WireNumber>,
    #[serde(rename = "after", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_after: MaybeMissing<WireNumber>,
    #[serde(rename = "limit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_limit: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ImMembersInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "query", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_query: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImSendInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "thread", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thread: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImReplyInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "thread", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thread: MaybeMissing<bool>,
});
crate::named_wire_record!(T_ImSendFileInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "quote", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_quote: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImReadImageInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
});
crate::named_wire_record!(T_ImReadFileInput {
    #[serde(rename = "chat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_chat: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
});
