#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SubagentCapacity {
    #[serde(rename = "running", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_running: WireNumber,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
});
pub type T_SubagentRunId = crate::brands::port_types_b84207b16b74::T_SubagentRunId;
crate::named_wire_record!(T_SubagentMemberNames {
    #[serde(rename = "self", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_self: WireText,
    #[serde(rename = "parent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parent: MaybeMissing<WireText>,
});
crate::wire_choices!(N_36_N_28_T_SubagentInterruptAuthority_V0_f_kind, V0 => "user");
crate::named_wire_record!(N_28_T_SubagentInterruptAuthority_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_36_N_28_T_SubagentInterruptAuthority_V0_f_kind,
});
crate::wire_choices!(N_36_N_28_T_SubagentInterruptAuthority_V1_f_kind, V0 => "ancestor");
crate::named_wire_record!(N_28_T_SubagentInterruptAuthority_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_36_N_28_T_SubagentInterruptAuthority_V1_f_kind,
    #[serde(rename = "agent", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agent: crate::wire_records::port_types_b1838fcc2826::T_Agent,
});
crate::tagged_wire_union!(T_SubagentInterruptAuthority, "kind",
    V0(N_28_T_SubagentInterruptAuthority_V0) => ["user"],
    V1(N_28_T_SubagentInterruptAuthority_V1) => ["ancestor"],
);
impl T_SubagentInterruptAuthority {
    pub fn from_user() -> Self { Self::V0(N_28_T_SubagentInterruptAuthority_V0 { f_kind: N_36_N_28_T_SubagentInterruptAuthority_V0_f_kind::V0 }) }
    pub fn from_ancestor(f_agent: crate::wire_records::port_types_b1838fcc2826::T_Agent) -> Self { Self::V1(N_28_T_SubagentInterruptAuthority_V1 { f_kind: N_36_N_28_T_SubagentInterruptAuthority_V1_f_kind::V0, f_agent }) }
}
crate::named_wire_record!(T_SubagentRunInfo {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: T_SubagentRunId,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "parentSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "local", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_local: bool,
});
crate::named_wire_record!(T_SubagentCapabilities {
    #[serde(rename = "agentOptions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentOptions: bool,
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: bool,
    #[serde(rename = "outputSchema", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputSchema: bool,
    #[serde(rename = "depthLimit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_depthLimit: bool,
});
crate::wire_choices!(N_23_T_SubagentStopReasonMap_f_completed, V0 => "completed");
crate::wire_choices!(N_23_T_SubagentStopReasonMap_f_aborted, V0 => "aborted");
crate::wire_choices!(N_23_T_SubagentStopReasonMap_f_error, V0 => "error");
crate::wire_choices!(N_23_T_SubagentStopReasonMap_f_max_tokens, V0 => "max-tokens");
crate::wire_choices!(N_23_T_SubagentStopReasonMap_f_refusal, V0 => "refusal");
crate::named_wire_record!(T_SubagentStopReasonMap {
    #[serde(rename = "completed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completed: N_23_T_SubagentStopReasonMap_f_completed,
    #[serde(rename = "aborted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_aborted: N_23_T_SubagentStopReasonMap_f_aborted,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: N_23_T_SubagentStopReasonMap_f_error,
    #[serde(rename = "max-tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_max_tokens: N_23_T_SubagentStopReasonMap_f_max_tokens,
    #[serde(rename = "refusal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_refusal: N_23_T_SubagentStopReasonMap_f_refusal,
});
