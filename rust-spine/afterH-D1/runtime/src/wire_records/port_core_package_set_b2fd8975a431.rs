#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopCorePackageRecord {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "integrity", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_integrity: WireText,
});
crate::named_wire_record!(T_DesktopCorePackageSet {
    #[serde(rename = "schemaVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_schemaVersion: crate::wire::LiteralInteger<1>,
    #[serde(rename = "packages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packages: Vec<T_DesktopCorePackageRecord>,
});
