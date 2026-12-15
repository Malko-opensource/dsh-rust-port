#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ClientArtifactBaseline {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "mtimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mtimeMs: WireNumber,
    #[serde(rename = "ctimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ctimeMs: WireNumber,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
});
