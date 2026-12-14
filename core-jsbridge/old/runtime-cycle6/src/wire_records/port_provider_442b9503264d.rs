#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GitLabLimits {
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
    #[serde(rename = "maxReviewThreads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReviewThreads: WireNumber,
    #[serde(rename = "maxCommits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCommits: WireNumber,
    #[serde(rename = "statusBatchSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statusBatchSize: WireNumber,
    #[serde(rename = "maxConcurrentRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxConcurrentRequests: WireNumber,
    #[serde(rename = "maxCachedVersionBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCachedVersionBytes: WireNumber,
});
