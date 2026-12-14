#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_HostSourceOptions {
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "topics", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_topics: Vec<WireText>,
    #[serde(rename = "maxQueuedRecords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedRecords: WireNumber,
    #[serde(rename = "maxQueuedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedBytes: WireNumber,
    #[serde(rename = "maxRecordsPerFrame", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRecordsPerFrame: WireNumber,
    #[serde(rename = "maxFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFrameBytes: WireNumber,
    #[serde(rename = "queryTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_queryTimeoutMs: WireNumber,
});
