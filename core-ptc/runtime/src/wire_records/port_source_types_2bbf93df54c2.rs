#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AutomationCandidate {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(T_SourceErrorCode, V0 => "SOURCE_CLOSED", V1 => "SOURCE_DISPOSAL_FAILED", V2 => "SOURCE_INPUT_TOO_LARGE", V3 => "SOURCE_TASK_RECEIVER_UNAVAILABLE", V4 => "SOURCE_TASK_UNAVAILABLE", V5 => "SOURCE_TASK_BUSY", V6 => "SOURCE_TASK_INACTIVE");
