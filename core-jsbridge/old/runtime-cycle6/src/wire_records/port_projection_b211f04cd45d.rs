#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ImageOffloadTarget {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "imageIndexes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_imageIndexes: Vec<WireNumber>,
});
crate::named_wire_record!(T_SessionEvent_ae679dfdba58 {
    #[serde(rename = "targets", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targets: Vec<T_ImageOffloadTarget>,
});

pub fn event_SessionEvent_ae679dfdba58(payload: &T_SessionEvent_ae679dfdba58) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![105, 109, 97, 103, 101, 47, 111, 102, 102, 108, 111, 97, 100]), payload)
}
