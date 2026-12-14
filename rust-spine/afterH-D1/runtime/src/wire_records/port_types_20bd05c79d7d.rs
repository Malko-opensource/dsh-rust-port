#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AskUserQuestionOption {
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_AskUserQuestionAnswerItem {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "selected", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selected: Vec<WireText>,
    #[serde(rename = "custom", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_custom: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_AskUserQuestionAnswer {
    #[serde(rename = "answers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_answers: Vec<T_AskUserQuestionAnswerItem>,
});
crate::wire_choices!(T_UserQuestionState, V0 => "open", V1 => "continued");
crate::named_wire_record!(T_SettledUserQuestion {
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    #[serde(rename = "answers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_answers: Vec<T_AskUserQuestionAnswerItem>,
});
