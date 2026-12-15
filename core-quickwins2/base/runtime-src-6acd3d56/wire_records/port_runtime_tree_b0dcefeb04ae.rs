#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopSharedPackage {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::named_wire_record!(T_DesktopRuntimeFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "sha256", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha256: WireText,
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: bool,
});
