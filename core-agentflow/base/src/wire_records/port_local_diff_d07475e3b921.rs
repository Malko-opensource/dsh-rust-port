#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DiffConfig {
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
});
crate::named_wire_record!(T_ForkPoint {
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "worktree", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_worktree: bool,
});
crate::named_wire_record!(T_SessionHead {
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: Nullable<WireText>,
});
