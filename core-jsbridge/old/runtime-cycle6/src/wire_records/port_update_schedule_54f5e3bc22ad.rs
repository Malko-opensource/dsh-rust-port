#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopUpdateScheduleConfig {
    #[serde(rename = "intervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_intervalMs: WireNumber,
    #[serde(rename = "maxBackoffMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBackoffMs: WireNumber,
    #[serde(rename = "jitter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jitter: WireNumber,
});
