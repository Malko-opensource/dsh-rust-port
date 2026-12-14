#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RemoteModelEmitResult {
    #[serde(rename = "js", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_js: WireText,
    #[serde(rename = "dts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dts: WireText,
    #[serde(rename = "dtsMap", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dtsMap: WireText,
});
