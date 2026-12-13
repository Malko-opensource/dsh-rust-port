#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SessionTitleProviderId = crate::brands::port_types_3c6919c1ca5e::T_SessionTitleProviderId;
crate::named_wire_record!(T_SessionTitleModelIdentity {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
});
crate::wire_choices!(N_28_N_20_T_SessionTitleSource_V0_f_kind, V0 => "fallback");
crate::named_wire_record!(N_20_T_SessionTitleSource_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_SessionTitleSource_V0_f_kind,
});
crate::wire_choices!(N_28_N_20_T_SessionTitleSource_V1_f_kind, V0 => "provider");
crate::named_wire_record!(N_20_T_SessionTitleSource_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_SessionTitleSource_V1_f_kind,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: T_SessionTitleProviderId,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<T_SessionTitleModelIdentity>,
});
crate::wire_choices!(N_28_N_20_T_SessionTitleSource_V2_f_kind, V0 => "user");
crate::named_wire_record!(N_20_T_SessionTitleSource_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_SessionTitleSource_V2_f_kind,
});
crate::tagged_wire_union!(T_SessionTitleSource, "kind",
    V0(N_20_T_SessionTitleSource_V0) => ["fallback"],
    V1(N_20_T_SessionTitleSource_V1) => ["provider"],
    V2(N_20_T_SessionTitleSource_V2) => ["user"],
);
impl T_SessionTitleSource {
    pub fn from_fallback() -> Self { Self::V0(N_20_T_SessionTitleSource_V0 { f_kind: N_28_N_20_T_SessionTitleSource_V0_f_kind::V0 }) }
    pub fn from_provider(f_provider: T_SessionTitleProviderId, f_model: MaybeMissing<T_SessionTitleModelIdentity>) -> Self { Self::V1(N_20_T_SessionTitleSource_V1 { f_kind: N_28_N_20_T_SessionTitleSource_V1_f_kind::V0, f_provider, f_model }) }
    pub fn from_user() -> Self { Self::V2(N_20_T_SessionTitleSource_V2 { f_kind: N_28_N_20_T_SessionTitleSource_V2_f_kind::V0 }) }
}
crate::named_wire_record!(T_SessionTitleEventData {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "messageSeqs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageSeqs: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_SessionTitleSource,
});
crate::named_wire_record!(T_SessionTitleSnapshot {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "messageSeqs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageSeqs: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_SessionTitleSource,
    #[serde(rename = "eventSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eventSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireNumber,
});
pub type T_TitleProjection = T_SessionTitleSnapshot;
crate::named_wire_record!(T_SessionTitleUserMessage {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_TitleInputState {
    #[serde(rename = "first", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_first: Nullable<T_SessionTitleUserMessage>,
    #[serde(rename = "count", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_count: WireNumber,
    #[serde(rename = "lastSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lastSeq: crate::wire_records::port_types_22a48cfd3f08::T_OptionalSessionSeq,
});
