#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReviewLimits {
    #[serde(rename = "maxReviewThreads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReviewThreads: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
    #[serde(rename = "maxConcurrentRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxConcurrentRequests: WireNumber,
});
crate::named_wire_record!(T_PositionFile {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: Nullable<WireNumber>,
    #[serde(rename = "baseSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseSha: WireText,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "oldPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldPath: WireText,
    #[serde(rename = "newPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newPath: WireText,
});
