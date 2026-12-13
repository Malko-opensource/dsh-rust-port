#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_PluginOperationRunId = crate::brands::port_diagnostic_d632abc46e58::T_PluginOperationRunId;
crate::named_wire_record!(T_PluginOperationRecord {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: T_PluginOperationRunId,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: crate::wire_records::port_types_cf1e3fe8b033::T_PluginOperation,
    #[serde(rename = "transportDropped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transportDropped: WireNumber,
});
