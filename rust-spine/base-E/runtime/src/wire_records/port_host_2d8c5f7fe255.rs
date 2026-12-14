#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_HostWorkspace {
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "canonicalPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canonicalPath: WireText,
    #[serde(rename = "fileUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fileUrl: WireText,
});
crate::named_wire_record!(T_HostSource {
    #[serde(rename = "fileUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fileUrl: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
