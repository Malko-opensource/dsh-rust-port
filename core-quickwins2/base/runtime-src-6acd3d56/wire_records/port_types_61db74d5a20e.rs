#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_WorkflowRunId = crate::brands::port_types_61db74d5a20e::T_WorkflowRunId;
crate::named_wire_record!(T_WorkflowPhase {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<WireText>,
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<WireText>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_WorkflowMeta {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "whenToUse", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_whenToUse: MaybeMissing<WireText>,
    #[serde(rename = "phases", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_phases: MaybeMissing<Vec<T_WorkflowPhase>>,
});
crate::wire_choices!(T_WorkflowStopReason, V0 => "completed", V1 => "cancelled", V2 => "error");
crate::named_wire_record!(T_WorkflowRunInfo {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_WorkflowRunId,
    #[serde(rename = "meta", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_meta: T_WorkflowMeta,
});
crate::named_wire_record!(T_WorkflowAgentInfo {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "phase", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_phase: MaybeMissing<WireText>,
    #[serde(rename = "childId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(T_WorkflowAgentOutcome, V0 => "completed", V1 => "failed", V2 => "cancelled");
crate::named_wire_record!(T_WorkflowAgentEndInfo {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "phase", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_phase: MaybeMissing<WireText>,
    #[serde(rename = "childId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: T_WorkflowAgentOutcome,
});
crate::named_wire_record!(T_WorkflowResultInfo {
    #[serde(rename = "stopReason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stopReason: T_WorkflowStopReason,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
    #[serde(rename = "errorCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_errorCode: MaybeMissing<crate::wire_records::port_index_be49d0208e61::T_WorkflowErrorCode>,
    #[serde(rename = "agentsStarted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentsStarted: WireNumber,
});
