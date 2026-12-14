#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionEvent_93305eb046fc {
    #[serde(rename = "compactionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compactionId: crate::brands::port_brand_22ceedc17211::T_CompactionId,
    #[serde(rename = "sourceCommandId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sourceCommandId: MaybeMissing<crate::brands::port_brand_dd6afa013d00::T_CommandId>,
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: Nullable<WireNumber>,
});
crate::named_wire_record!(T_SessionEvent_ef046ee4d61a {
    #[serde(rename = "compactionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compactionId: crate::brands::port_brand_22ceedc17211::T_CompactionId,
    #[serde(rename = "sourceCommandId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sourceCommandId: MaybeMissing<crate::brands::port_brand_dd6afa013d00::T_CommandId>,
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: Nullable<WireNumber>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_27_T_SessionEvent_b663edf62d6e_f_shadowedRange {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
});
crate::named_wire_record!(T_SessionEvent_b663edf62d6e {
    #[serde(rename = "shadowedRange", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shadowedRange: N_27_T_SessionEvent_b663edf62d6e_f_shadowedRange,
    #[serde(rename = "shadowedSeqs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shadowedSeqs: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    #[serde(rename = "shadowedTokenCount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shadowedTokenCount: WireNumber,
});

pub fn event_SessionEvent_93305eb046fc(payload: &T_SessionEvent_93305eb046fc) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![99, 111, 109, 112, 97, 99, 116, 105, 111, 110, 47, 115, 116, 97, 114, 116]), payload)
}

pub fn event_SessionEvent_ef046ee4d61a(payload: &T_SessionEvent_ef046ee4d61a) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![99, 111, 109, 112, 97, 99, 116, 105, 111, 110, 47, 101, 110, 100]), payload)
}

pub fn event_SessionEvent_b663edf62d6e(payload: &T_SessionEvent_b663edf62d6e) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![99, 111, 109, 112, 97, 99, 116, 105, 111, 110, 47, 112, 114, 117, 110, 101]), payload)
}
pub use crate::brands::port_brand_22ceedc17211::T_CompactionId as T_CompactionId;
