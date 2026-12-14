#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GitMarketIndexSource {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "ref", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ref: MaybeMissing<WireText>,
});
