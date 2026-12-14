#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_JobStatus, V0 => "running", V1 => "stopping", V2 => "completed", V3 => "killed", V4 => "failed");
crate::wire_choices!(N_12_T_JobKindMap_f_bash, V0 => "bash");
crate::named_wire_record!(T_JobKindMap {
    #[serde(rename = "bash", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bash: N_12_T_JobKindMap_f_bash,
});
crate::wire_choices!(T_JobChannel, V0 => "stdout", V1 => "stderr", V2 => "log");
crate::named_wire_record!(T_JobChunk {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "channel", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_channel: MaybeMissing<T_JobChannel>,
    #[serde(rename = "gapBefore", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_gapBefore: MaybeMissing<True>,
});
crate::named_wire_record!(N_9_T_JobView_f_output {
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
    #[serde(rename = "earliest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_earliest: WireNumber,
    #[serde(rename = "spillPaths", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_spillPaths: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_JobView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "owner", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_owner: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "outputLimitBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_outputLimitBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_JobStatus,
    #[serde(rename = "progress", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_progress: MaybeMissing<WireText>,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<WireText>,
    #[serde(rename = "exitCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exitCode: MaybeMissing<WireNumber>,
    #[serde(rename = "startedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedAt: WireNumber,
    #[serde(rename = "finishedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_finishedAt: MaybeMissing<WireNumber>,
    #[serde(rename = "output", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output: N_9_T_JobView_f_output,
});
