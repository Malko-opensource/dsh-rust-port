#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_MergedDecision, V0 => "allow", V1 => "ask", V2 => "deny", V3 => "none");
crate::named_wire_record!(T_MergedHookOutcome {
    #[serde(rename = "decision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_decision: T_MergedDecision,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
    #[serde(rename = "stop", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stop: bool,
    #[serde(rename = "stopReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stopReason: MaybeMissing<WireText>,
    #[serde(rename = "additionalContext", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_additionalContext: Vec<WireText>,
    #[serde(rename = "systemMessages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_systemMessages: Vec<WireText>,
});
