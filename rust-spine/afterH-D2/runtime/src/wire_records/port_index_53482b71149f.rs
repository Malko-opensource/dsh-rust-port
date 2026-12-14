#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_8_T_Config_f_toolLoading, V0 => "eager", V1 => "on-demand");
crate::named_wire_record!(T_Config {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "toolLoading", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolLoading: N_8_T_Config_f_toolLoading,
});
