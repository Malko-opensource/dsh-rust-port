#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_N_8_T_Config_f_maxDepth_Text, V0 => "provider-managed");
crate::wire_shape_union!(N_8_T_Config_f_maxDepth, Number(WireNumber), Text(N_23_N_8_T_Config_f_maxDepth_Text));
crate::named_wire_record!(T_Config {
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
    #[serde(rename = "allowedAgentPresets", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowedAgentPresets: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "toolName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolName: MaybeMissing<WireText>,
    #[serde(rename = "modelSelection", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelSelection: MaybeMissing<bool>,
    #[serde(rename = "modelDiscovery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelDiscovery: MaybeMissing<bool>,
    #[serde(rename = "agentOptions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentOptions: MaybeMissing<crate::wire_records::port_runtime_types_10dd3fc7dd12::T_AgentOptions>,
    #[serde(rename = "maxDepth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDepth: MaybeMissing<N_8_T_Config_f_maxDepth>,
});
