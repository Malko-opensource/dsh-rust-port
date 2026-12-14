#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_17_T_RequestDefaults_f_thinking, V0 => "enabled", V1 => "disabled");
crate::wire_choices!(N_17_T_RequestDefaults_f_reasoningEffort, V0 => "off", V1 => "low", V2 => "high", V3 => "max");
crate::named_wire_record!(T_RequestDefaults {
    #[serde(rename = "thinking", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thinking: MaybeMissing<N_17_T_RequestDefaults_f_thinking>,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<N_17_T_RequestDefaults_f_reasoningEffort>,
});
