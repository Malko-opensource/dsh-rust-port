#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OperationJournalLimits {
    #[serde(rename = "segmentBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_segmentBytes: WireNumber,
    #[serde(rename = "recordBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recordBytes: WireNumber,
    #[serde(rename = "queuedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_queuedBytes: WireNumber,
});
crate::named_wire_record!(T_OperationJournalStatus {
    #[serde(rename = "dropped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dropped: WireNumber,
    #[serde(rename = "failed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failed: WireNumber,
    #[serde(rename = "queuedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_queuedBytes: WireNumber,
    #[serde(rename = "disabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_disabled: bool,
    #[serde(rename = "repairedSegments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repairedSegments: WireNumber,
});
