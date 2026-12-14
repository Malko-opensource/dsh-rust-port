#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_FetchLimits {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxTarballBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTarballBytes: WireNumber,
});
pub type T_GitTransports = Vec<WireText>;
