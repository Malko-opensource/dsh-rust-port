#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_25_T_ClientRuntimeCapability_f_type, V0 => "client-runtime");
crate::named_wire_record!(T_ClientRuntimeCapability {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_T_ClientRuntimeCapability_f_type,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: WireText,
});
