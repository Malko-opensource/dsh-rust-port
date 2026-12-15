#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OperationHistoryReadLimits {
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "recordBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recordBytes: WireNumber,
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: WireNumber,
});
crate::named_wire_record!(T_OperationHistoryReadResult {
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: Vec<crate::wire_records::port_diagnostic_d632abc46e58::T_PluginOperationRecord>,
    #[serde(rename = "bytesRead", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytesRead: WireNumber,
    #[serde(rename = "filesRead", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filesRead: WireNumber,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "invalidRecords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_invalidRecords: WireNumber,
    #[serde(rename = "unavailableFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_unavailableFiles: WireNumber,
    #[serde(rename = "cancelled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancelled: bool,
});
