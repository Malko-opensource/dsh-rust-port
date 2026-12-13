#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_FileCommandInstallation {
    #[serde(rename = "destination", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_destination: WireText,
    #[serde(rename = "launcher", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_launcher: WireText,
    #[serde(rename = "linkHelper", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_linkHelper: WireText,
});
