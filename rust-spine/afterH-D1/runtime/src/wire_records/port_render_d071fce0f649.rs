#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PublicJobSnapshot {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: crate::wire_records::port_view_2419c3ad2d56::T_JobStatus,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<WireText>,
    #[serde(rename = "startedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedAt: WireNumber,
    #[serde(rename = "finishedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_finishedAt: MaybeMissing<WireNumber>,
});
