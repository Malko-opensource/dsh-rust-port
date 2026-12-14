#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_8_T_Config_f_mode, V0 => "native", V1 => "ptc");
crate::named_wire_record!(T_Config {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_8_T_Config_f_mode,
});
