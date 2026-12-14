#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ImageTree {
    #[serde(rename = "mount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mount: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
});
crate::named_wire_record!(T_ConfigTree {
    #[serde(rename = "mount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mount: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
    #[serde(rename = "scanRoster", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scanRoster: MaybeMissing<bool>,
});
crate::named_wire_record!(T_ImageInstallation {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "manifest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_manifest: WireText,
});
