#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OperationReportLimits {
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "recordBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recordBytes: WireNumber,
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: WireNumber,
    #[serde(rename = "outputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputBytes: WireNumber,
});
