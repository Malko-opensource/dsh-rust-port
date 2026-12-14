#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_VersionFile {
    #[serde(rename = "oldPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldPath: WireText,
    #[serde(rename = "newPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newPath: WireText,
    #[serde(rename = "diff", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diff: WireText,
});
crate::named_wire_record!(T_PositionVersion {
    #[serde(rename = "base", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base: WireText,
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireText,
    #[serde(rename = "head", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_head: WireText,
});
