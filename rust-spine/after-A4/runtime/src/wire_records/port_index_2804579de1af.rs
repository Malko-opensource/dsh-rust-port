#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<WireText>,
    #[serde(rename = "maxConcurrentAgents", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxConcurrentAgents: MaybeMissing<WireNumber>,
    #[serde(rename = "maxTotalAgents", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTotalAgents: MaybeMissing<WireNumber>,
    #[serde(rename = "maxItemsPerCall", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxItemsPerCall: MaybeMissing<WireNumber>,
    #[serde(rename = "syncTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_syncTimeoutMs: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_types_b9f0ccb9f2d4::T_WorkerLimits as T_WorkerLimits;
