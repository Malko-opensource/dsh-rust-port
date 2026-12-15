#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_NativeFileApplication {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "default", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_default: bool,
    #[serde(rename = "icon", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_icon: Nullable<WireText>,
});
