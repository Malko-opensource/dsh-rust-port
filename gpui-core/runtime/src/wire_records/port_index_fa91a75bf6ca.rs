#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_47_N_34_T_AgentLoopTestDependenciesOptions_f_tools_f_mode, V0 => "native", V1 => "ptc");
crate::named_wire_record!(N_34_T_AgentLoopTestDependenciesOptions_f_tools {
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<N_47_N_34_T_AgentLoopTestDependenciesOptions_f_tools_f_mode>,
    #[serde(rename = "maxParallelSubCalls", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxParallelSubCalls: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_AgentLoopTestDependenciesOptions {
    #[serde(rename = "workingDirectory", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_workingDirectory: MaybeMissing<bool>,
    #[serde(rename = "systemPrompt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_systemPrompt: MaybeMissing<crate::wire_records::port_index_e2798c556958::T_Config>,
    #[serde(rename = "tools", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tools: MaybeMissing<N_34_T_AgentLoopTestDependenciesOptions_f_tools>,
});
