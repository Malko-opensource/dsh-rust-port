#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DwsArchive {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "sha256", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha256: WireText,
});
crate::named_wire_record!(N_19_T_DwsReleaseOptions_f_profile {
    #[serde(rename = "home", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_home: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_DwsReleaseOptions {
    #[serde(rename = "binDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_binDir: MaybeMissing<WireText>,
    #[serde(rename = "skillsDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_skillsDir: MaybeMissing<WireText>,
    #[serde(rename = "releaseUrls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_releaseUrls: Vec<WireText>,
    #[serde(rename = "releaseTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_releaseTimeoutMs: WireNumber,
    #[serde(rename = "profile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_profile: MaybeMissing<N_19_T_DwsReleaseOptions_f_profile>,
});
