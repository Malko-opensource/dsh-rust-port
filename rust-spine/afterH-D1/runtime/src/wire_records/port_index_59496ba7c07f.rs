#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "openBrowser", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_openBrowser: bool,
    #[serde(rename = "printUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_printUrl: bool,
    #[serde(rename = "surfaceContext", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_surfaceContext: bool,
    #[serde(rename = "publicUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_publicUrl: MaybeMissing<WireText>,
});
