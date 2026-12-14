#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_N_8_T_Config_f_maxBytes_Text, V0 => "auto");
crate::wire_shape_union!(N_8_T_Config_f_maxBytes, Text(N_23_N_8_T_Config_f_maxBytes_Text), Number(WireNumber));
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxFrames", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFrames: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: N_8_T_Config_f_maxBytes,
    #[serde(rename = "requestTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTimeoutMs: WireNumber,
    #[serde(rename = "maxPendingRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPendingRequests: WireNumber,
    #[serde(rename = "maxQueuedEvents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedEvents: WireNumber,
});
