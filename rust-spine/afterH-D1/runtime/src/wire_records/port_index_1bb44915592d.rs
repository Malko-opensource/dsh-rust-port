#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "writeEveryEvents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writeEveryEvents: WireNumber,
    #[serde(rename = "writeIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writeIntervalMs: WireNumber,
});
