#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StartedWorkflowChild {
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: WireNumber,
    #[serde(rename = "childId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childId: WireText,
});
crate::named_wire_record!(T_WorkflowChildRequest {
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: WireNumber,
});
crate::wire_choices!(N_26_N_18_T_WorkflowProgress_V0_f_type, V0 => "phase");
crate::named_wire_record!(N_18_T_WorkflowProgress_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_WorkflowProgress_V0_f_type,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
});
crate::wire_choices!(N_26_N_18_T_WorkflowProgress_V1_f_type, V0 => "log");
crate::named_wire_record!(N_18_T_WorkflowProgress_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_WorkflowProgress_V1_f_type,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_26_N_18_T_WorkflowProgress_V2_f_type, V0 => "agent-start");
crate::named_wire_record!(N_18_T_WorkflowProgress_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_WorkflowProgress_V2_f_type,
    #[serde(rename = "info", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_info: crate::wire_records::port_types_61db74d5a20e::T_WorkflowAgentInfo,
});
crate::wire_choices!(N_26_N_18_T_WorkflowProgress_V3_f_type, V0 => "agent-end");
crate::named_wire_record!(N_18_T_WorkflowProgress_V3 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_WorkflowProgress_V3_f_type,
    #[serde(rename = "info", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_info: crate::wire_records::port_types_61db74d5a20e::T_WorkflowAgentEndInfo,
});
crate::tagged_wire_union!(T_WorkflowProgress, "type",
    V0(N_18_T_WorkflowProgress_V0) => ["phase"],
    V1(N_18_T_WorkflowProgress_V1) => ["log"],
    V2(N_18_T_WorkflowProgress_V2) => ["agent-start"],
    V3(N_18_T_WorkflowProgress_V3) => ["agent-end"],
);
impl T_WorkflowProgress {
    pub fn from_phase(f_title: WireText) -> Self { Self::V0(N_18_T_WorkflowProgress_V0 { f_type: N_26_N_18_T_WorkflowProgress_V0_f_type::V0, f_title }) }
    pub fn from_log(f_message: WireText) -> Self { Self::V1(N_18_T_WorkflowProgress_V1 { f_type: N_26_N_18_T_WorkflowProgress_V1_f_type::V0, f_message }) }
}
