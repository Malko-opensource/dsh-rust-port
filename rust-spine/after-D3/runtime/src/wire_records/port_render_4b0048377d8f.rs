#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LspToolInput {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: crate::wire_records::port_types_59cb04789618::T_LspOperation,
    #[serde(rename = "filePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filePath: WireText,
    #[serde(rename = "position", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_position: crate::wire_records::port_types_59cb04789618::T_LspPosition,
});
crate::named_wire_record!(T_LspToolArgs {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: WireText,
    #[serde(rename = "file_path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file_path: WireText,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireNumber,
    #[serde(rename = "character", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_character: WireNumber,
});
