#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SharedToolTier, V0 => "view", V1 => "write");
crate::named_wire_record!(T_SharedEditArguments {
    #[serde(rename = "filePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filePath: WireText,
    #[serde(rename = "oldString", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldString: WireText,
    #[serde(rename = "newString", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newString: WireText,
    #[serde(rename = "replaceAll", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_replaceAll: bool,
});
