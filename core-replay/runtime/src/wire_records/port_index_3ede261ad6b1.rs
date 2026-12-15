#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "activationSkills", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activationSkills: Vec<WireText>,
    #[serde(rename = "maxImages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImages: WireNumber,
    #[serde(rename = "maxImagePixels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImagePixels: WireNumber,
    #[serde(rename = "maxImageDimension", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageDimension: WireNumber,
    #[serde(rename = "maxImageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageBytes: WireNumber,
});
pub use crate::wire_records::port_error_2075a32353ae::T_OfficeToolErrorCode as T_OfficeToolErrorCode;
