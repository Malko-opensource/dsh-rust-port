#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionLogBatchOptions {
    #[serde(rename = "maxBatchEvents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBatchEvents: WireNumber,
    #[serde(rename = "maxBatchBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBatchBytes: WireNumber,
    #[serde(rename = "batchDelayMillis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_batchDelayMillis: WireNumber,
});
