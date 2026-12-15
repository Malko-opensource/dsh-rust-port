#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_JobToolCall {
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: crate::wire_records::port_types_22a48cfd3f08::T_SessionEventField_4a776dabd389,
    #[serde(rename = "rootCallId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rootCallId: crate::wire_records::port_types_22a48cfd3f08::T_SessionEventField_4a776dabd389,
});
crate::named_wire_record!(T_JobRegisteredData {
    #[serde(rename = "jobId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jobId: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "startedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedAt: WireNumber,
    #[serde(rename = "toolCall", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCall: MaybeMissing<T_JobToolCall>,
});
crate::wire_choices!(T_JobSettleCause, V0 => "producer", V1 => "kill", V2 => "teardown");
crate::wire_choices!(N_16_T_JobSettledData_f_status, V0 => "completed", V1 => "killed", V2 => "failed");
crate::named_wire_record!(T_JobSettledData {
    #[serde(rename = "jobId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jobId: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "startedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedAt: WireNumber,
    #[serde(rename = "toolCall", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCall: MaybeMissing<T_JobToolCall>,
    #[serde(rename = "finishedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_finishedAt: WireNumber,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_16_T_JobSettledData_f_status,
    #[serde(rename = "cause", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cause: T_JobSettleCause,
    #[serde(rename = "producerReported", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_producerReported: bool,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<WireText>,
});
crate::wire_choices!(N_12_T_JobOutcome_f_status, V0 => "completed", V1 => "killed", V2 => "failed");
crate::named_wire_record!(T_JobOutcome {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_12_T_JobOutcome_f_status,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<WireText>,
    #[serde(rename = "exitCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exitCode: MaybeMissing<WireNumber>,
    #[serde(rename = "result", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_result: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_JobSourceRead {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "nextOffset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nextOffset: WireNumber,
    #[serde(rename = "lossy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lossy: bool,
    #[serde(rename = "spillPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_spillPath: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_JobAppendOptions {
    #[serde(rename = "channel", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_channel: MaybeMissing<crate::wire_records::port_view_2419c3ad2d56::T_JobChannel>,
    #[serde(rename = "gapBefore", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_gapBefore: MaybeMissing<True>,
});
crate::named_wire_record!(T_JobRead {
    #[serde(rename = "chunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_chunks: Vec<crate::wire_records::port_view_2419c3ad2d56::T_JobChunk>,
    #[serde(rename = "lossy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lossy: bool,
    #[serde(rename = "result", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_result: MaybeMissing<WireText>,
    #[serde(rename = "job", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView,
});
crate::named_wire_record!(T_JobOutputRead {
    #[serde(rename = "chunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_chunks: Vec<crate::wire_records::port_view_2419c3ad2d56::T_JobChunk>,
    #[serde(rename = "next", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_next: WireNumber,
    #[serde(rename = "lossy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lossy: bool,
});
crate::wire_choices!(N_18_N_10_T_JobEvent_V0_f_type, V0 => "registered", V1 => "progress", V2 => "stopping", V3 => "removed");
crate::named_wire_record!(N_10_T_JobEvent_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_18_N_10_T_JobEvent_V0_f_type,
    #[serde(rename = "job", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView,
});
crate::wire_choices!(N_18_N_10_T_JobEvent_V1_f_type, V0 => "settled");
crate::named_wire_record!(N_10_T_JobEvent_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_18_N_10_T_JobEvent_V1_f_type,
    #[serde(rename = "job", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView,
    #[serde(rename = "cause", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cause: T_JobSettleCause,
    #[serde(rename = "awaited", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_awaited: bool,
});
crate::wire_choices!(N_18_N_10_T_JobEvent_V2_f_type, V0 => "output");
crate::named_wire_record!(N_10_T_JobEvent_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_18_N_10_T_JobEvent_V2_f_type,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    #[serde(rename = "owner", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_owner: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::tagged_wire_union!(T_JobEvent, "type",
    V0(N_10_T_JobEvent_V0) => ["registered", "progress", "stopping", "removed"],
    V1(N_10_T_JobEvent_V1) => ["settled"],
    V2(N_10_T_JobEvent_V2) => ["output"],
);
impl T_JobEvent {
    pub fn from_settled(f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView, f_cause: T_JobSettleCause, f_awaited: bool) -> Self { Self::V1(N_10_T_JobEvent_V1 { f_type: N_18_N_10_T_JobEvent_V1_f_type::V0, f_job, f_cause, f_awaited }) }
    pub fn from_output(f_id: crate::brands::port_brand_8ce26f8934a8::T_JobId, f_owner: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_total: WireNumber) -> Self { Self::V2(N_10_T_JobEvent_V2 { f_type: N_18_N_10_T_JobEvent_V2_f_type::V0, f_id, f_owner, f_total }) }
}
pub type T_SessionEvent_0f0768d8a8f4 = T_JobRegisteredData;
pub type T_SessionEvent_64d401887224 = T_JobSettledData;

pub fn event_SessionEvent_0f0768d8a8f4(payload: &T_SessionEvent_0f0768d8a8f4) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![106, 111, 98, 47, 114, 101, 103, 105, 115, 116, 101, 114, 101, 100]), payload)
}

pub fn event_SessionEvent_64d401887224(payload: &T_SessionEvent_64d401887224) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![106, 111, 98, 47, 115, 101, 116, 116, 108, 101, 100]), payload)
}
pub use crate::brands::port_brand_8ce26f8934a8::T_JobId as T_JobId;
pub use crate::wire_records::port_view_2419c3ad2d56::T_JobChannel as T_JobChannel;
pub use crate::wire_records::port_view_2419c3ad2d56::T_JobChunk as T_JobChunk;
pub use crate::wire_records::port_view_2419c3ad2d56::T_JobStatus as T_JobStatus;
pub use crate::wire_records::port_view_2419c3ad2d56::T_JobView as T_JobView;
