#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_UpstreamSkillSelection {
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: WireText,
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
    #[serde(rename = "exclude", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exclude: Vec<WireText>,
    #[serde(rename = "license", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_license: WireText,
});
crate::named_wire_record!(T_UpstreamSkillSet {
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: WireText,
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
    #[serde(rename = "exclude", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exclude: Vec<WireText>,
    #[serde(rename = "license", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_license: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "sha256", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha256: WireText,
});
crate::named_wire_record!(T_UpstreamSkillsRegistration {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "entry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entry: WireText,
    #[serde(rename = "set", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_set: T_UpstreamSkillSet,
    #[serde(rename = "skillsDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_skillsDir: MaybeMissing<WireText>,
});
