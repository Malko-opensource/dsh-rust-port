#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkerLimits {
    #[serde(rename = "maxConcurrentAgents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxConcurrentAgents: WireNumber,
    #[serde(rename = "maxTotalAgents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTotalAgents: WireNumber,
    #[serde(rename = "maxItemsPerCall", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxItemsPerCall: WireNumber,
    #[serde(rename = "syncTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_syncTimeoutMs: WireNumber,
});
