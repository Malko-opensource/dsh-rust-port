#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PollIntervals {
    #[serde(rename = "activeIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activeIntervalMs: WireNumber,
    #[serde(rename = "idleIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idleIntervalMs: WireNumber,
    #[serde(rename = "maxBackoffMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBackoffMs: WireNumber,
});
