#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_VersionFileDiff {
    #[serde(rename = "oldPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldPath: WireText,
    #[serde(rename = "newPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newPath: WireText,
    #[serde(rename = "diff", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diff: WireText,
});
