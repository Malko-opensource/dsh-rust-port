#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PanelConfig {
    #[serde(rename = "gitCommand", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gitCommand: WireText,
    #[serde(rename = "gitTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gitTimeoutMs: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
    #[serde(rename = "maxDiffBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDiffBytes: WireNumber,
    #[serde(rename = "maxUntrackedFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxUntrackedFiles: WireNumber,
    #[serde(rename = "readinessTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readinessTimeoutMs: WireNumber,
    #[serde(rename = "statusMaxAgeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statusMaxAgeMs: WireNumber,
    #[serde(rename = "worktreePrefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_worktreePrefix: WireText,
});
