#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ScheduleRuntimeLimits {
    #[serde(rename = "retention", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retention: crate::wire_records::port_types_dc26c652f488::T_DeliveryRetentionBounds,
    #[serde(rename = "newSessionIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newSessionIntervalMs: WireNumber,
});
