#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ForgeCheckout {
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: Nullable<WireText>,
    #[serde(rename = "linked", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_linked: bool,
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: Nullable<WireText>,
});
crate::wire_choices!(N_28_N_20_T_ForgeCheckoutState_V0_f_state, V0 => "pending");
crate::named_wire_record!(N_20_T_ForgeCheckoutState_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_ForgeCheckoutState_V0_f_state,
});
crate::wire_choices!(N_28_N_20_T_ForgeCheckoutState_V1_f_state, V0 => "none");
crate::named_wire_record!(N_20_T_ForgeCheckoutState_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_ForgeCheckoutState_V1_f_state,
});
crate::wire_choices!(N_28_N_20_T_ForgeCheckoutState_V2_f_state, V0 => "failed");
crate::named_wire_record!(N_20_T_ForgeCheckoutState_V2 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_ForgeCheckoutState_V2_f_state,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_28_N_20_T_ForgeCheckoutState_V3_f_state, V0 => "ready");
crate::named_wire_record!(N_20_T_ForgeCheckoutState_V3 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_ForgeCheckoutState_V3_f_state,
    #[serde(rename = "checkout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checkout: T_ForgeCheckout,
});
crate::tagged_wire_union!(T_ForgeCheckoutState, "state",
    V0(N_20_T_ForgeCheckoutState_V0) => ["pending"],
    V1(N_20_T_ForgeCheckoutState_V1) => ["none"],
    V2(N_20_T_ForgeCheckoutState_V2) => ["failed"],
    V3(N_20_T_ForgeCheckoutState_V3) => ["ready"],
);
impl T_ForgeCheckoutState {
    pub fn from_pending() -> Self { Self::V0(N_20_T_ForgeCheckoutState_V0 { f_state: N_28_N_20_T_ForgeCheckoutState_V0_f_state::V0 }) }
    pub fn from_none() -> Self { Self::V1(N_20_T_ForgeCheckoutState_V1 { f_state: N_28_N_20_T_ForgeCheckoutState_V1_f_state::V0 }) }
    pub fn from_failed(f_message: WireText) -> Self { Self::V2(N_20_T_ForgeCheckoutState_V2 { f_state: N_28_N_20_T_ForgeCheckoutState_V2_f_state::V0, f_message }) }
    pub fn from_ready(f_checkout: T_ForgeCheckout) -> Self { Self::V3(N_20_T_ForgeCheckoutState_V3 { f_state: N_28_N_20_T_ForgeCheckoutState_V3_f_state::V0, f_checkout }) }
}
crate::named_wire_record!(T_ForgeSessionWorktree {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: WireText,
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: Nullable<WireText>,
    #[serde(rename = "baseCommit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseCommit: WireText,
    #[serde(rename = "repositoryRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repositoryRoot: WireText,
});
crate::wire_choices!(N_24_N_16_T_WorktreeRecord_V0_f_action, V0 => "request");
crate::named_wire_record!(N_16_T_WorktreeRecord_V0 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_24_N_16_T_WorktreeRecord_V0_f_action,
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: Nullable<WireText>,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_24_N_16_T_WorktreeRecord_V1_f_action, V0 => "cancel");
crate::named_wire_record!(N_16_T_WorktreeRecord_V1 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_24_N_16_T_WorktreeRecord_V1_f_action,
});
crate::wire_choices!(N_24_N_16_T_WorktreeRecord_V2_f_action, V0 => "created");
crate::named_wire_record!(N_16_T_WorktreeRecord_V2 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_24_N_16_T_WorktreeRecord_V2_f_action,
    #[serde(rename = "worktree", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_worktree: T_ForgeSessionWorktree,
});
crate::wire_choices!(N_24_N_16_T_WorktreeRecord_V3_f_action, V0 => "restoring");
crate::named_wire_record!(N_16_T_WorktreeRecord_V3 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_24_N_16_T_WorktreeRecord_V3_f_action,
});
crate::wire_choices!(N_24_N_16_T_WorktreeRecord_V4_f_action, V0 => "restored");
crate::named_wire_record!(N_16_T_WorktreeRecord_V4 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_24_N_16_T_WorktreeRecord_V4_f_action,
});
crate::tagged_wire_union!(T_WorktreeRecord, "action",
    V0(N_16_T_WorktreeRecord_V0) => ["request"],
    V1(N_16_T_WorktreeRecord_V1) => ["cancel"],
    V2(N_16_T_WorktreeRecord_V2) => ["created"],
    V3(N_16_T_WorktreeRecord_V3) => ["restoring"],
    V4(N_16_T_WorktreeRecord_V4) => ["restored"],
);
impl T_WorktreeRecord {
    pub fn from_request(f_from: Nullable<WireText>, f_name: MaybeMissing<WireText>) -> Self { Self::V0(N_16_T_WorktreeRecord_V0 { f_action: N_24_N_16_T_WorktreeRecord_V0_f_action::V0, f_from, f_name }) }
    pub fn from_cancel() -> Self { Self::V1(N_16_T_WorktreeRecord_V1 { f_action: N_24_N_16_T_WorktreeRecord_V1_f_action::V0 }) }
    pub fn from_created(f_worktree: T_ForgeSessionWorktree) -> Self { Self::V2(N_16_T_WorktreeRecord_V2 { f_action: N_24_N_16_T_WorktreeRecord_V2_f_action::V0, f_worktree }) }
    pub fn from_restoring() -> Self { Self::V3(N_16_T_WorktreeRecord_V3 { f_action: N_24_N_16_T_WorktreeRecord_V3_f_action::V0 }) }
    pub fn from_restored() -> Self { Self::V4(N_16_T_WorktreeRecord_V4 { f_action: N_24_N_16_T_WorktreeRecord_V4_f_action::V0 }) }
}
crate::named_wire_record!(T_ForgeWorktreeRequest {
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: Nullable<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: Nullable<WireText>,
});
crate::named_wire_record!(T_ForgeWorktreeState {
    #[serde(rename = "request", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_request: Nullable<T_ForgeWorktreeRequest>,
    #[serde(rename = "created", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_created: Nullable<T_ForgeSessionWorktree>,
    #[serde(rename = "locked", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locked: bool,
    #[serde(rename = "stepped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stepped: bool,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: Nullable<WireText>,
    #[serde(rename = "restoring", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_restoring: bool,
});
crate::wire_choices!(T_ForgeWorktreeBlocker, V0 => "not-git", V1 => "outside-writable-root", V2 => "read-only");
crate::wire_choices!(N_23_T_ForgeWorktreeCreation_f_phase, V0 => "fetch", V1 => "prepare", V2 => "checkout");
crate::named_wire_record!(T_ForgeWorktreeCreation {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_23_T_ForgeWorktreeCreation_f_phase,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: WireText,
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: Nullable<WireText>,
    #[serde(rename = "fetch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fetch: bool,
    #[serde(rename = "held", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_held: bool,
});
crate::wire_choices!(N_26_T_ForgeWorktreeRestoration_f_phase, V0 => "prepare", V1 => "checkout");
crate::named_wire_record!(T_ForgeWorktreeRestoration {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_26_T_ForgeWorktreeRestoration_f_phase,
});
crate::wire_choices!(N_22_T_ForgeWorktreeFailure_f_phase, V0 => "fetch", V1 => "prepare", V2 => "checkout");
crate::named_wire_record!(T_ForgeWorktreeFailure {
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: Nullable<WireText>,
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: Nullable<WireText>,
    #[serde(rename = "fetch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fetch: bool,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_22_T_ForgeWorktreeFailure_f_phase,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "exists", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exists: bool,
});
crate::wire_choices!(T_ForgeWorktreeWaiting, V0 => "creation", V1 => "restoration");
crate::named_wire_record!(T_ForgeMissingWorktree {
    #[serde(rename = "branchExists", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branchExists: Nullable<bool>,
});
crate::named_wire_record!(T_ForgePanelWorktree {
    #[serde(rename = "editable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_editable: bool,
    #[serde(rename = "blocker", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blocker: Nullable<T_ForgeWorktreeBlocker>,
    #[serde(rename = "namePrefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_namePrefix: WireText,
    #[serde(rename = "request", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_request: Nullable<T_ForgeWorktreeRequest>,
    #[serde(rename = "created", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_created: Nullable<T_ForgeSessionWorktree>,
    #[serde(rename = "creation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_creation: Nullable<T_ForgeWorktreeCreation>,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: Nullable<T_ForgeWorktreeFailure>,
    #[serde(rename = "missing", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_missing: Nullable<T_ForgeMissingWorktree>,
    #[serde(rename = "restoration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_restoration: Nullable<T_ForgeWorktreeRestoration>,
    #[serde(rename = "waiting", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_waiting: Nullable<T_ForgeWorktreeWaiting>,
});
crate::named_wire_record!(T_ForgeChangeRequestListState {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: crate::wire_records::port_types_38b7658d735e::T_ChangeRequestState,
    #[serde(rename = "draft", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_draft: bool,
    #[serde(rename = "mergeability", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeability: crate::wire_records::port_types_38b7658d735e::T_Mergeability,
    #[serde(rename = "reviewDecision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewDecision: crate::wire_records::port_types_38b7658d735e::T_ReviewDecision,
    #[serde(rename = "checksRollup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checksRollup: crate::wire_records::port_types_38b7658d735e::T_ChecksRollup,
    #[serde(rename = "number", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_number: WireNumber,
});
crate::wire_choices!(N_39_N_31_T_ForgeChangeRequestStatesFrame_V0_f_type, V0 => "baseline");
crate::named_wire_record!(N_31_T_ForgeChangeRequestStatesFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_39_N_31_T_ForgeChangeRequestStatesFrame_V0_f_type,
    #[serde(rename = "states", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_states: Vec<T_ForgeChangeRequestListState>,
});
crate::wire_choices!(N_39_N_31_T_ForgeChangeRequestStatesFrame_V1_f_type, V0 => "changed");
crate::named_wire_record!(N_31_T_ForgeChangeRequestStatesFrame_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_39_N_31_T_ForgeChangeRequestStatesFrame_V1_f_type,
    #[serde(rename = "states", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_states: Vec<T_ForgeChangeRequestListState>,
});
crate::tagged_wire_union!(T_ForgeChangeRequestStatesFrame, "type",
    V0(N_31_T_ForgeChangeRequestStatesFrame_V0) => ["baseline"],
    V1(N_31_T_ForgeChangeRequestStatesFrame_V1) => ["changed"],
);
impl T_ForgeChangeRequestStatesFrame {
    pub fn from_baseline(f_states: Vec<T_ForgeChangeRequestListState>) -> Self { Self::V0(N_31_T_ForgeChangeRequestStatesFrame_V0 { f_type: N_39_N_31_T_ForgeChangeRequestStatesFrame_V0_f_type::V0, f_states }) }
    pub fn from_changed(f_states: Vec<T_ForgeChangeRequestListState>) -> Self { Self::V1(N_31_T_ForgeChangeRequestStatesFrame_V1 { f_type: N_39_N_31_T_ForgeChangeRequestStatesFrame_V1_f_type::V0, f_states }) }
}
crate::named_wire_record!(T_ForgeReviewList {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Nullable<Vec<crate::wire_records::port_types_38b7658d735e::T_ChangeRequestSummary>>,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
    #[serde(rename = "fetchedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fetchedAt: Nullable<WireNumber>,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: Nullable<crate::wire_records::port_types_38b7658d735e::T_ForgeFailure>,
});
crate::named_wire_record!(T_ForgeReviewRepository {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(N_17_T_ForgeReviewHost_f_lists {
    #[serde(rename = "review-requested", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_review_requested: MaybeMissing<T_ForgeReviewList>,
    #[serde(rename = "authored", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_authored: MaybeMissing<T_ForgeReviewList>,
    #[serde(rename = "involved", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_involved: MaybeMissing<T_ForgeReviewList>,
});
crate::named_wire_record!(T_ForgeReviewHost {
    #[serde(rename = "forge", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_forge: WireText,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "viewer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewer: Nullable<WireText>,
    #[serde(rename = "signIn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signIn: Nullable<WireText>,
    #[serde(rename = "lists", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lists: N_17_T_ForgeReviewHost_f_lists,
});
crate::named_wire_record!(T_ForgeReviewFrame {
    #[serde(rename = "hosts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hosts: Vec<T_ForgeReviewHost>,
    #[serde(rename = "reading", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reading: bool,
});
crate::named_wire_record!(T_ForgeReviewCountFrame {
    #[serde(rename = "reviewRequested", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewRequested: Nullable<WireNumber>,
});
crate::named_wire_record!(T_ForgeBaseBranch {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "worktree", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_worktree: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ForgeRemoteDefault {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "worktree", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_worktree: MaybeMissing<WireText>,
    #[serde(rename = "remote", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remote: WireText,
});
crate::named_wire_record!(T_ForgeRemoteBranches {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: Nullable<WireText>,
    #[serde(rename = "branches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branches: Vec<T_ForgeBaseBranch>,
});
crate::named_wire_record!(T_ForgeWorktreeBases {
    #[serde(rename = "current", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_current: Nullable<T_ForgeBaseBranch>,
    #[serde(rename = "defaults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaults: Vec<T_ForgeRemoteDefault>,
    #[serde(rename = "local", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_local: Vec<T_ForgeBaseBranch>,
    #[serde(rename = "remotes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remotes: Vec<T_ForgeRemoteBranches>,
});
crate::named_wire_record!(T_ForgeAutomaticBase {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "worktree", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_worktree: bool,
});
crate::named_wire_record!(T_ForgeBaseBranches {
    #[serde(rename = "automatic", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_automatic: Nullable<T_ForgeAutomaticBase>,
    #[serde(rename = "remote", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remote: Vec<T_ForgeBaseBranch>,
    #[serde(rename = "local", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_local: Vec<T_ForgeBaseBranch>,
});
crate::named_wire_record!(T_ForgeCommitRange {
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: WireText,
    #[serde(rename = "to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_to: WireText,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalScope_V0_f_kind, V0 => "branch");
crate::named_wire_record!(N_17_T_ForgeLocalScope_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalScope_V0_f_kind,
    #[serde(rename = "head", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_head: MaybeMissing<WireText>,
    #[serde(rename = "base", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base: Nullable<WireText>,
    #[serde(rename = "commits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commits: Nullable<T_ForgeCommitRange>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalScope_V1_f_kind, V0 => "uncommitted");
crate::named_wire_record!(N_17_T_ForgeLocalScope_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalScope_V1_f_kind,
    #[serde(rename = "head", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_head: MaybeMissing<WireText>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalScope_V2_f_kind, V0 => "unstaged");
crate::named_wire_record!(N_17_T_ForgeLocalScope_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalScope_V2_f_kind,
    #[serde(rename = "head", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_head: MaybeMissing<WireText>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalScope_V3_f_kind, V0 => "staged");
crate::named_wire_record!(N_17_T_ForgeLocalScope_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalScope_V3_f_kind,
    #[serde(rename = "head", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_head: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_ForgeLocalScope, "kind",
    V0(N_17_T_ForgeLocalScope_V0) => ["branch"],
    V1(N_17_T_ForgeLocalScope_V1) => ["uncommitted"],
    V2(N_17_T_ForgeLocalScope_V2) => ["unstaged"],
    V3(N_17_T_ForgeLocalScope_V3) => ["staged"],
);
impl T_ForgeLocalScope {
    pub fn from_branch(f_head: MaybeMissing<WireText>, f_base: Nullable<WireText>, f_commits: Nullable<T_ForgeCommitRange>) -> Self { Self::V0(N_17_T_ForgeLocalScope_V0 { f_kind: N_25_N_17_T_ForgeLocalScope_V0_f_kind::V0, f_head, f_base, f_commits }) }
    pub fn from_uncommitted(f_head: MaybeMissing<WireText>) -> Self { Self::V1(N_17_T_ForgeLocalScope_V1 { f_kind: N_25_N_17_T_ForgeLocalScope_V1_f_kind::V0, f_head }) }
    pub fn from_unstaged(f_head: MaybeMissing<WireText>) -> Self { Self::V2(N_17_T_ForgeLocalScope_V2 { f_kind: N_25_N_17_T_ForgeLocalScope_V2_f_kind::V0, f_head }) }
    pub fn from_staged(f_head: MaybeMissing<WireText>) -> Self { Self::V3(N_17_T_ForgeLocalScope_V3 { f_kind: N_25_N_17_T_ForgeLocalScope_V3_f_kind::V0, f_head }) }
}
crate::named_wire_record!(T_ForgeDiffHunk {
    #[serde(rename = "oldStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldStart: WireNumber,
    #[serde(rename = "oldLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldLines: WireNumber,
    #[serde(rename = "newStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newStart: WireNumber,
    #[serde(rename = "newLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newLines: WireNumber,
    #[serde(rename = "lines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lines: Vec<WireText>,
});
crate::wire_choices!(T_ForgeDiffStatus, V0 => "added", V1 => "deleted", V2 => "modified", V3 => "renamed");
crate::wire_choices!(T_ForgeFileLayer, V0 => "interface", V1 => "implementation", V2 => "test");
crate::named_wire_record!(T_ForgeDiffFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "previousPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_previousPath: Nullable<WireText>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_ForgeDiffStatus,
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
    pub f_hunks: Vec<T_ForgeDiffHunk>,
    #[serde(rename = "layer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_layer: T_ForgeFileLayer,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
});
crate::named_wire_record!(T_ForgeLocalDiff {
    #[serde(rename = "base", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base: Nullable<WireText>,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_ForgeDiffFile>,
    #[serde(rename = "omitted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omitted: WireNumber,
    #[serde(rename = "worktree", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_worktree: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ForgeLocalWriteFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalWrite_V0_f_kind, V0 => "stage");
crate::named_wire_record!(N_17_T_ForgeLocalWrite_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalWrite_V0_f_kind,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_ForgeLocalWriteFile>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalWrite_V1_f_kind, V0 => "unstage");
crate::named_wire_record!(N_17_T_ForgeLocalWrite_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalWrite_V1_f_kind,
    #[serde(rename = "paths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_paths: Vec<WireText>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalWrite_V2_f_kind, V0 => "restore");
crate::named_wire_record!(N_17_T_ForgeLocalWrite_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalWrite_V2_f_kind,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_ForgeLocalWriteFile>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLocalWrite_V3_f_kind, V0 => "reindex");
crate::named_wire_record!(N_17_T_ForgeLocalWrite_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLocalWrite_V3_f_kind,
    #[serde(rename = "tree", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tree: WireText,
    #[serde(rename = "paths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_paths: Vec<WireText>,
});
crate::tagged_wire_union!(T_ForgeLocalWrite, "kind",
    V0(N_17_T_ForgeLocalWrite_V0) => ["stage"],
    V1(N_17_T_ForgeLocalWrite_V1) => ["unstage"],
    V2(N_17_T_ForgeLocalWrite_V2) => ["restore"],
    V3(N_17_T_ForgeLocalWrite_V3) => ["reindex"],
);
impl T_ForgeLocalWrite {
    pub fn from_stage(f_files: Vec<T_ForgeLocalWriteFile>) -> Self { Self::V0(N_17_T_ForgeLocalWrite_V0 { f_kind: N_25_N_17_T_ForgeLocalWrite_V0_f_kind::V0, f_files }) }
    pub fn from_unstage(f_paths: Vec<WireText>) -> Self { Self::V1(N_17_T_ForgeLocalWrite_V1 { f_kind: N_25_N_17_T_ForgeLocalWrite_V1_f_kind::V0, f_paths }) }
    pub fn from_restore(f_files: Vec<T_ForgeLocalWriteFile>) -> Self { Self::V2(N_17_T_ForgeLocalWrite_V2 { f_kind: N_25_N_17_T_ForgeLocalWrite_V2_f_kind::V0, f_files }) }
    pub fn from_reindex(f_tree: WireText, f_paths: Vec<WireText>) -> Self { Self::V3(N_17_T_ForgeLocalWrite_V3 { f_kind: N_25_N_17_T_ForgeLocalWrite_V3_f_kind::V0, f_tree, f_paths }) }
}
crate::named_wire_record!(T_ForgeLocalWriteResult {
    #[serde(rename = "undo", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_undo: Nullable<WireText>,
});
crate::named_wire_record!(T_ForgeChangeRequestDiff {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_ForgeDiffFile>,
    #[serde(rename = "localAhead", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_localAhead: Nullable<WireNumber>,
    #[serde(rename = "fileUrls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fileUrls: crate::wire::WireMap<WireText>,
});
pub type T_ForgeLensId = crate::brands::port_types_eae90564a431::T_ForgeLensId;
crate::named_wire_record!(T_ForgeLensFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "previousPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_previousPath: Nullable<WireText>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_ForgeDiffStatus,
    #[serde(rename = "binary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binary: bool,
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<T_ForgeDiffHunk>,
    #[serde(rename = "layer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_layer: T_ForgeFileLayer,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
});
crate::named_wire_record!(T_ForgeLineRange {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireNumber,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: WireNumber,
});
crate::named_wire_record!(N_15_T_ForgeLensKeep_f_ranges {
    #[serde(rename = "old", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_old: Vec<T_ForgeLineRange>,
    #[serde(rename = "new", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_new: Vec<T_ForgeLineRange>,
});
crate::named_wire_record!(T_ForgeLensKeep {
    #[serde(rename = "ranges", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ranges: MaybeMissing<N_15_T_ForgeLensKeep_f_ranges>,
});
crate::named_wire_record!(T_ForgeLensResult {
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: crate::wire::WireMap<T_ForgeLensKeep>,
});
crate::wire_choices!(N_25_N_17_T_ForgeLensSource_V0_f_kind, V0 => "local");
crate::named_wire_record!(N_17_T_ForgeLensSource_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLensSource_V0_f_kind,
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: T_ForgeLocalScope,
});
crate::wire_choices!(N_25_N_17_T_ForgeLensSource_V1_f_kind, V0 => "change");
crate::named_wire_record!(N_17_T_ForgeLensSource_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_ForgeLensSource_V1_f_kind,
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: crate::wire_records::port_types_38b7658d735e::T_ChangeRequestRef,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "commits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commits: Nullable<T_ForgeCommitRange>,
});
crate::tagged_wire_union!(T_ForgeLensSource, "kind",
    V0(N_17_T_ForgeLensSource_V0) => ["local"],
    V1(N_17_T_ForgeLensSource_V1) => ["change"],
);
impl T_ForgeLensSource {
    pub fn from_local(f_scope: T_ForgeLocalScope) -> Self { Self::V0(N_17_T_ForgeLensSource_V0 { f_kind: N_25_N_17_T_ForgeLensSource_V0_f_kind::V0, f_scope }) }
    pub fn from_change(f_ref: crate::wire_records::port_types_38b7658d735e::T_ChangeRequestRef, f_headSha: WireText, f_commits: Nullable<T_ForgeCommitRange>) -> Self { Self::V1(N_17_T_ForgeLensSource_V1 { f_kind: N_25_N_17_T_ForgeLensSource_V1_f_kind::V0, f_ref, f_headSha, f_commits }) }
}
crate::wire_choices!(N_40_N_32_N_18_T_ForgeLensRequest_f_source_V0_f_kind, V0 => "local");
crate::named_wire_record!(N_32_N_18_T_ForgeLensRequest_f_source_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_40_N_32_N_18_T_ForgeLensRequest_f_source_V0_f_kind,
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: T_ForgeLocalScope,
});
crate::wire_choices!(N_40_N_32_N_18_T_ForgeLensRequest_f_source_V1_f_kind, V0 => "change");
crate::named_wire_record!(N_32_N_18_T_ForgeLensRequest_f_source_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_40_N_32_N_18_T_ForgeLensRequest_f_source_V1_f_kind,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "commits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commits: Nullable<T_ForgeCommitRange>,
});
crate::tagged_wire_union!(N_18_T_ForgeLensRequest_f_source, "kind",
    V0(N_32_N_18_T_ForgeLensRequest_f_source_V0) => ["local"],
    V1(N_32_N_18_T_ForgeLensRequest_f_source_V1) => ["change"],
);
impl N_18_T_ForgeLensRequest_f_source {
    pub fn from_local(f_scope: T_ForgeLocalScope) -> Self { Self::V0(N_32_N_18_T_ForgeLensRequest_f_source_V0 { f_kind: N_40_N_32_N_18_T_ForgeLensRequest_f_source_V0_f_kind::V0, f_scope }) }
    pub fn from_change(f_url: WireText, f_commits: Nullable<T_ForgeCommitRange>) -> Self { Self::V1(N_32_N_18_T_ForgeLensRequest_f_source_V1 { f_kind: N_40_N_32_N_18_T_ForgeLensRequest_f_source_V1_f_kind::V0, f_url, f_commits }) }
}
crate::named_wire_record!(T_ForgeLensRequest {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: N_18_T_ForgeLensRequest_f_source,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "lens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lens: WireText,
});
crate::wire_choices!(N_24_N_16_T_ForgeLensFrame_V0_f_kind, V0 => "progress");
crate::named_wire_record!(N_16_T_ForgeLensFrame_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ForgeLensFrame_V0_f_kind,
    #[serde(rename = "done", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_done: WireNumber,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::wire_choices!(N_24_N_16_T_ForgeLensFrame_V1_f_kind, V0 => "result");
crate::named_wire_record!(N_16_T_ForgeLensFrame_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ForgeLensFrame_V1_f_kind,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: crate::wire::WireMap<T_ForgeLensKeep>,
});
crate::tagged_wire_union!(T_ForgeLensFrame, "kind",
    V0(N_16_T_ForgeLensFrame_V0) => ["progress"],
    V1(N_16_T_ForgeLensFrame_V1) => ["result"],
);
impl T_ForgeLensFrame {
    pub fn from_progress(f_done: WireNumber, f_total: WireNumber) -> Self { Self::V0(N_16_T_ForgeLensFrame_V0 { f_kind: N_24_N_16_T_ForgeLensFrame_V0_f_kind::V0, f_done, f_total }) }
    pub fn from_result(f_files: crate::wire::WireMap<T_ForgeLensKeep>) -> Self { Self::V1(N_16_T_ForgeLensFrame_V1 { f_kind: N_24_N_16_T_ForgeLensFrame_V1_f_kind::V0, f_files }) }
}
crate::named_wire_record!(T_ForgeRegisteredLens {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
});
crate::named_wire_record!(T_ForgeExtensionState {
    #[serde(rename = "lenses", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lenses: Vec<T_ForgeRegisteredLens>,
    #[serde(rename = "maxAnnotationsPerFile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAnnotationsPerFile: WireNumber,
});
crate::named_wire_record!(T_ForgeLocalCommits {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "commits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commits: Vec<crate::wire_records::port_types_38b7658d735e::T_ForgeCommit>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_ForgeChangedFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "additions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_additions: WireNumber,
    #[serde(rename = "deletions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deletions: WireNumber,
    #[serde(rename = "binary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binary: bool,
});
crate::named_wire_record!(T_ForgeLocalChanges {
    #[serde(rename = "base", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base: WireText,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_ForgeChangedFile>,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "gitCommand", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_gitCommand: MaybeMissing<WireText>,
    #[serde(rename = "gitTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_gitTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "graceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_graceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOutputBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOutputBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "readinessTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readinessTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxBranches", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxBranches: MaybeMissing<WireNumber>,
    #[serde(rename = "worktreePrefix", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_worktreePrefix: MaybeMissing<WireText>,
    #[serde(rename = "maxDiffBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDiffBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxUntrackedFiles", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxUntrackedFiles: MaybeMissing<WireNumber>,
    #[serde(rename = "maxCachedDiffBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxCachedDiffBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxCommits", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxCommits: MaybeMissing<WireNumber>,
    #[serde(rename = "testPaths", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_testPaths: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "interfacePaths", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_interfacePaths: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "maxCachedReviewBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxCachedReviewBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "reviewRefreshMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reviewRefreshMs: MaybeMissing<WireNumber>,
    #[serde(rename = "statusMaxAgeMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_statusMaxAgeMs: MaybeMissing<WireNumber>,
    #[serde(rename = "lensTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lensTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxLensReadBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxLensReadBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxCachedLensBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxCachedLensBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxAnnotationsPerFile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxAnnotationsPerFile: MaybeMissing<WireNumber>,
    #[serde(rename = "reviewListIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reviewListIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "reviewCountIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reviewCountIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "reviewMaxBackoffMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reviewMaxBackoffMs: MaybeMissing<WireNumber>,
    #[serde(rename = "reviewPageSize", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reviewPageSize: MaybeMissing<WireNumber>,
});
