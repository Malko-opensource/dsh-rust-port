#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ParsedDiffFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "previousPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_previousPath: Nullable<WireText>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: crate::wire_records::port_types_eae90564a431::T_ForgeDiffStatus,
    #[serde(rename = "binary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binary: bool,
    #[serde(rename = "oversized", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oversized: bool,
    #[serde(rename = "untracked", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_untracked: bool,
    #[serde(rename = "submodule", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_submodule: bool,
    #[serde(rename = "additions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_additions: WireNumber,
    #[serde(rename = "deletions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deletions: WireNumber,
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<crate::wire_records::port_types_eae90564a431::T_ForgeDiffHunk>,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
});
