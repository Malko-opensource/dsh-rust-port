#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_25_T_ClientConsoleCapability_f_type, V0 => "client-console");
crate::named_wire_record!(T_ClientConsoleCapability {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_T_ClientConsoleCapability_f_type,
});
