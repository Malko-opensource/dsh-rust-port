#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionListMetadata {
    #[serde(rename = "blank", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blank: bool,
    #[serde(rename = "lastPromptAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastPromptAt: Nullable<WireNumber>,
});
crate::wire_choices!(T_SessionEventSurface, V0 => "current", V1 => "shadowed", V2 => "log-only");
crate::named_wire_record!(T_SessionEventTraceRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
});
crate::named_wire_record!(T_SessionEventReadRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "before", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_before: MaybeMissing<WireNumber>,
    #[serde(rename = "after", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_after: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_SessionResultRange {
    #[serde(rename = "from", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_from: MaybeMissing<WireNumber>,
    #[serde(rename = "to", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_to: MaybeMissing<WireNumber>,
});
crate::wire_choices!(T_SessionAvailability, V0 => "live", V1 => "persisted");
crate::wire_choices!(N_29_N_21_T_SessionResultFilter_V0_f_kind, V0 => "id");
crate::named_wire_record!(N_21_T_SessionResultFilter_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_SessionResultFilter_V0_f_kind,
    #[serde(rename = "values", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_values: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::wire_choices!(N_29_N_21_T_SessionResultFilter_V1_f_kind, V0 => "cwd");
crate::named_wire_record!(N_21_T_SessionResultFilter_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_SessionResultFilter_V1_f_kind,
    #[serde(rename = "values", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_values: Vec<Nullable<WireText>>,
});
crate::wire_choices!(N_29_N_21_T_SessionResultFilter_V2_f_kind, V0 => "created-at");
crate::named_wire_record!(N_21_T_SessionResultFilter_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_SessionResultFilter_V2_f_kind,
    #[serde(rename = "from", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_from: MaybeMissing<WireNumber>,
    #[serde(rename = "to", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_to: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_29_N_21_T_SessionResultFilter_V3_f_kind, V0 => "parent");
crate::named_wire_record!(N_21_T_SessionResultFilter_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_SessionResultFilter_V3_f_kind,
    #[serde(rename = "values", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_values: Vec<Nullable<crate::brands::port_types_22a48cfd3f08::T_SessionId>>,
});
crate::wire_choices!(N_29_N_21_T_SessionResultFilter_V4_f_kind, V0 => "availability");
crate::named_wire_record!(N_21_T_SessionResultFilter_V4 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_SessionResultFilter_V4_f_kind,
    #[serde(rename = "values", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_values: Vec<T_SessionAvailability>,
});
crate::tagged_wire_union!(T_SessionResultFilter, "kind",
    V0(N_21_T_SessionResultFilter_V0) => ["id"],
    V1(N_21_T_SessionResultFilter_V1) => ["cwd"],
    V2(N_21_T_SessionResultFilter_V2) => ["created-at"],
    V3(N_21_T_SessionResultFilter_V3) => ["parent"],
    V4(N_21_T_SessionResultFilter_V4) => ["availability"],
);
impl T_SessionResultFilter {
    pub fn from_id(f_values: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>) -> Self { Self::V0(N_21_T_SessionResultFilter_V0 { f_kind: N_29_N_21_T_SessionResultFilter_V0_f_kind::V0, f_values }) }
    pub fn from_cwd(f_values: Vec<Nullable<WireText>>) -> Self { Self::V1(N_21_T_SessionResultFilter_V1 { f_kind: N_29_N_21_T_SessionResultFilter_V1_f_kind::V0, f_values }) }
    pub fn from_parent(f_values: Vec<Nullable<crate::brands::port_types_22a48cfd3f08::T_SessionId>>) -> Self { Self::V3(N_21_T_SessionResultFilter_V3 { f_kind: N_29_N_21_T_SessionResultFilter_V3_f_kind::V0, f_values }) }
    pub fn from_availability(f_values: Vec<T_SessionAvailability>) -> Self { Self::V4(N_21_T_SessionResultFilter_V4 { f_kind: N_29_N_21_T_SessionResultFilter_V4_f_kind::V0, f_values }) }
}
pub use crate::brands::port_cursor_f75c554c5312::T_SessionSearchCursor as T_SessionSearchCursor;
