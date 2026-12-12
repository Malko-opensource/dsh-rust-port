#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AppIdentity {
    #[serde(rename = "product", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_product: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "suffix", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_suffix: MaybeMissing<WireText>,
});
