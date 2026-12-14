#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReadToolCaps {
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
    #[serde(rename = "maxLineLength", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLineLength: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "streamMinSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_streamMinSize: WireNumber,
});
