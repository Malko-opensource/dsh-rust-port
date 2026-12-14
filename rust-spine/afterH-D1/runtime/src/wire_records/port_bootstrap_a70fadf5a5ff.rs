#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DaemonBundle {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "protocol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_protocol: WireNumber,
    #[serde(rename = "node", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_node: WireText,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
});
