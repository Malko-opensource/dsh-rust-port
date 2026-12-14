#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_JobListRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(N_14_T_JobListFrame_f_type, V0 => "rows");
crate::named_wire_record!(T_JobListFrame {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_14_T_JobListFrame_f_type,
    #[serde(rename = "jobs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jobs: Vec<crate::wire_records::port_view_2419c3ad2d56::T_JobView>,
});
crate::named_wire_record!(T_JobKillRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "jobId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jobId: crate::brands::port_brand_8ce26f8934a8::T_JobId,
});
crate::wire_choices!(N_14_T_JobKillValue_f_outcome, V0 => "requested", V1 => "already-finished");
crate::named_wire_record!(T_JobKillValue {
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: N_14_T_JobKillValue_f_outcome,
});
crate::named_wire_record!(T_JobFollowRequest {
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "jobId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jobId: crate::brands::port_brand_8ce26f8934a8::T_JobId,
    #[serde(rename = "from", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_from: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_24_N_16_T_JobFollowFrame_V0_f_type, V0 => "opened");
crate::named_wire_record!(N_16_T_JobFollowFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_N_16_T_JobFollowFrame_V0_f_type,
    #[serde(rename = "job", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView,
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: WireNumber,
});
crate::wire_choices!(N_24_N_16_T_JobFollowFrame_V1_f_type, V0 => "output");
crate::named_wire_record!(N_16_T_JobFollowFrame_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_N_16_T_JobFollowFrame_V1_f_type,
    #[serde(rename = "chunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_chunks: Vec<crate::wire_records::port_view_2419c3ad2d56::T_JobChunk>,
    #[serde(rename = "next", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_next: WireNumber,
    #[serde(rename = "lossy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lossy: MaybeMissing<True>,
});
crate::wire_choices!(N_24_N_16_T_JobFollowFrame_V2_f_type, V0 => "status");
crate::named_wire_record!(N_16_T_JobFollowFrame_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_N_16_T_JobFollowFrame_V2_f_type,
    #[serde(rename = "job", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView,
});
crate::tagged_wire_union!(T_JobFollowFrame, "type",
    V0(N_16_T_JobFollowFrame_V0) => ["opened"],
    V1(N_16_T_JobFollowFrame_V1) => ["output"],
    V2(N_16_T_JobFollowFrame_V2) => ["status"],
);
impl T_JobFollowFrame {
    pub fn from_opened(f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView, f_from: WireNumber) -> Self { Self::V0(N_16_T_JobFollowFrame_V0 { f_type: N_24_N_16_T_JobFollowFrame_V0_f_type::V0, f_job, f_from }) }
    pub fn from_output(f_chunks: Vec<crate::wire_records::port_view_2419c3ad2d56::T_JobChunk>, f_next: WireNumber, f_lossy: MaybeMissing<True>) -> Self { Self::V1(N_16_T_JobFollowFrame_V1 { f_type: N_24_N_16_T_JobFollowFrame_V1_f_type::V0, f_chunks, f_next, f_lossy }) }
    pub fn from_status(f_job: crate::wire_records::port_view_2419c3ad2d56::T_JobView) -> Self { Self::V2(N_16_T_JobFollowFrame_V2 { f_type: N_24_N_16_T_JobFollowFrame_V2_f_type::V0, f_job }) }
}
pub use crate::wire_records::port_view_2419c3ad2d56::T_JobChunk as T_JobChunk;
pub use crate::wire_records::port_view_2419c3ad2d56::T_JobView as T_JobView;
