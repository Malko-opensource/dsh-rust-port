#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LoweredModule {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "lowered", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lowered: bool,
    #[serde(rename = "moduleRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_moduleRequests: Vec<WireText>,
    #[serde(rename = "metaResolveRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_metaResolveRequests: Vec<WireText>,
});
