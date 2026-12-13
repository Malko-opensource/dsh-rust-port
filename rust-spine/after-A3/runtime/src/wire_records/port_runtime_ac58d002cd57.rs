#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Asset {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "sha256", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha256: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
});
crate::named_wire_record!(T_RuntimePaths {
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: WireText,
    #[serde(rename = "vad", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_vad: WireText,
    #[serde(rename = "worker", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_worker: WireText,
});
