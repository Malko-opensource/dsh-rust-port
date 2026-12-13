#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CreateWorktreeRequest {
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "from", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_from: MaybeMissing<WireText>,
    #[serde(rename = "fetch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fetch: MaybeMissing<bool>,
});
crate::named_wire_record!(T_CreatedWorktree {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: WireText,
    #[serde(rename = "baseCommit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseCommit: WireText,
    #[serde(rename = "repositoryRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repositoryRoot: WireText,
});
crate::named_wire_record!(T_EnterWorktreeRequest {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_EnteredWorktree {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "branch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_branch: MaybeMissing<WireText>,
    #[serde(rename = "repositoryRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repositoryRoot: WireText,
});
crate::wire_choices!(T_CreateWorktreePhase, V0 => "fetch", V1 => "prepare", V2 => "checkout");
crate::named_wire_record!(T_RestoreWorktreeRequest {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: WireText,
    #[serde(rename = "baseCommit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseCommit: WireText,
    #[serde(rename = "repositoryRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repositoryRoot: WireText,
});
crate::named_wire_record!(T_RestoredWorktree {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "branchRecreated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branchRecreated: bool,
});
crate::named_wire_record!(T_WorktreeCreation {
    #[serde(rename = "worktree", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_worktree: T_CreatedWorktree,
    #[serde(rename = "owned", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owned: bool,
});
crate::wire_choices!(N_17_T_WorktreeCleanup_f_status, V0 => "scheduled", V1 => "retained", V2 => "removed", V3 => "failed");
crate::named_wire_record!(T_WorktreeCleanup {
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_17_T_WorktreeCleanup_f_status,
});
