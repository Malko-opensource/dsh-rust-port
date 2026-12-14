#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PublishedVersion {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "publishedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_publishedAt: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<WireText>,
    #[serde(rename = "prerelease", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prerelease: bool,
});
