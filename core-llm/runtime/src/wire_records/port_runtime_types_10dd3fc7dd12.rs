#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AgentOptions {
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<WireText>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<WireText>,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_CancelOptions {
    #[serde(rename = "keepInbox", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_keepInbox: MaybeMissing<bool>,
});
crate::wire_choices!(T_AgentStatus, V0 => "idle", V1 => "running");
crate::wire_choices!(T_SessionStartSource, V0 => "startup", V1 => "resume", V2 => "clear", V3 => "compact");
pub use crate::wire_records::port_types_22a48cfd3f08::T_AgentCancelCause as T_AgentCancelCause;
