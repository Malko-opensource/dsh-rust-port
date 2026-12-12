#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RunDefinition {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "methods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_methods: Vec<WireText>,
});
crate::named_wire_record!(T_RpcLimits {
    #[serde(rename = "maxFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFrameBytes: WireNumber,
    #[serde(rename = "maxMessageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMessageBytes: WireNumber,
    #[serde(rename = "maxPending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPending: WireNumber,
    #[serde(rename = "cancelGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancelGraceMs: WireNumber,
});
