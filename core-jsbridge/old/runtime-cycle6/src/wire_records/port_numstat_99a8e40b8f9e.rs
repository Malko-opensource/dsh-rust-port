#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_NumstatEntry {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "oldPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_oldPath: MaybeMissing<WireText>,
    #[serde(rename = "added", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_added: WireNumber,
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: WireNumber,
    #[serde(rename = "binary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binary: bool,
});
