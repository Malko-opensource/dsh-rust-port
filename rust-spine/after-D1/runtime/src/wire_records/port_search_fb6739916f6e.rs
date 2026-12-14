#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SearchLimits {
    #[serde(rename = "maxResults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResults: WireNumber,
    #[serde(rename = "maxEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntries: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "stderrMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderrMaxBytes: WireNumber,
});
crate::named_wire_record!(T_SearchSpec {
    #[serde(rename = "maxResults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResults: WireNumber,
    #[serde(rename = "maxEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntries: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "stderrMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderrMaxBytes: WireNumber,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "query", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_query: WireText,
    #[serde(rename = "excludedPaths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_excludedPaths: Vec<WireText>,
    #[serde(rename = "includeHidden", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_includeHidden: bool,
    #[serde(rename = "respectGitignore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_respectGitignore: bool,
});
