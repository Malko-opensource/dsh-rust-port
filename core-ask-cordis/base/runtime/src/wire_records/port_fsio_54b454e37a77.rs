#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LocalTarget {
    #[serde(rename = "displayPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayPath: WireText,
    #[serde(rename = "targetKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetKey: crate::brands::port_types_abcc7d84842f::T_FsTargetKey,
});
crate::wire_choices!(N_10_T_PathInfo_f_type, V0 => "file", V1 => "directory", V2 => "other");
crate::named_wire_record!(T_PathInfo {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::brands::port_types_abcc7d84842f::T_FsVersion,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_10_T_PathInfo_f_type,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
});
crate::wire_choices!(N_14_T_PathLinkInfo_f_type, V0 => "file", V1 => "directory", V2 => "symlink", V3 => "other");
crate::named_wire_record!(T_PathLinkInfo {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::brands::port_types_abcc7d84842f::T_FsVersion,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_14_T_PathLinkInfo_f_type,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
});
crate::wire_choices!(N_15_T_LocalDirEntry_f_type, V0 => "file", V1 => "directory", V2 => "other");
crate::named_wire_record!(T_LocalDirEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_15_T_LocalDirEntry_f_type,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_LocalTarget,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<crate::brands::port_types_abcc7d84842f::T_FsVersion>,
    #[serde(rename = "size", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_size: MaybeMissing<WireNumber>,
});
crate::wire_choices!(T_LineEndings, V0 => "LF", V1 => "CRLF");
