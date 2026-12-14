#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "consent", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_consent: crate::wire_records::port_consent_7942466e425b::T_ConsentMode,
    #[serde(rename = "workspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspace: WireText,
});
