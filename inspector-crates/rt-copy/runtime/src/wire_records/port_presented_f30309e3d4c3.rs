#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_PresentedAction, V0 => "open", V1 => "reveal");
crate::wire_choices!(N_34_N_15_T_PresentedHost_f_fileManager_present, V0 => "finder", V1 => "explorer", V2 => "directory");
crate::named_wire_record!(T_PresentedHost {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "available", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_available: bool,
    #[serde(rename = "fileManager", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fileManager: Nullable<N_34_N_15_T_PresentedHost_f_fileManager_present>,
});
