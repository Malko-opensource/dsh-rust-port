#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_InspectorEndpointInfo {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "port", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_port: WireNumber,
    #[serde(rename = "targetId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetId: WireText,
});
