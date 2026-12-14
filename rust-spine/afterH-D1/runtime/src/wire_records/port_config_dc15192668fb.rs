#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "idleTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idleTimeoutMs: WireNumber,
});
crate::named_wire_record!(T_ResolvedOptions {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: crate::brands::port_types_ebb7331d5690::T_SynthesisProviderId,
    #[serde(rename = "idleTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idleTimeoutMs: WireNumber,
});
