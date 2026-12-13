#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_InspectorQueryConnectionOptions {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFrameBytes: WireNumber,
});
