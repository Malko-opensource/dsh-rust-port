#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RepositoryLocation {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "project", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_project: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
});
crate::named_wire_record!(T_DetailLimits {
    #[serde(rename = "maxDocumentBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDocumentBytes: WireNumber,
    #[serde(rename = "maxImageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageBytes: WireNumber,
    #[serde(rename = "ttlMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ttlMs: WireNumber,
});
