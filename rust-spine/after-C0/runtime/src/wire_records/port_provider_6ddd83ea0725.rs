#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GitHubLimits {
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
    #[serde(rename = "maxReviewThreads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReviewThreads: WireNumber,
    #[serde(rename = "snapshotBatchSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_snapshotBatchSize: WireNumber,
    #[serde(rename = "briefBatchSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_briefBatchSize: WireNumber,
    #[serde(rename = "maxCommits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCommits: WireNumber,
    #[serde(rename = "maxViewedFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxViewedFiles: WireNumber,
    #[serde(rename = "maxViewerItems", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxViewerItems: WireNumber,
});
