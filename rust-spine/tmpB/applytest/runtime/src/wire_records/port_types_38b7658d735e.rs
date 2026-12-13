#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ForgeRepository {
    #[serde(rename = "forge", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_forge: WireText,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_ChangeRequestRef {
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: T_ForgeRepository,
    #[serde(rename = "number", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_number: WireNumber,
});
pub type T_ChangeRequestKey = crate::brands::port_types_38b7658d735e::T_ChangeRequestKey;
crate::wire_choices!(T_ChangeRequestState, V0 => "open", V1 => "closed", V2 => "merged");
crate::wire_choices!(T_CheckState, V0 => "pending", V1 => "success", V2 => "failure", V3 => "neutral", V4 => "skipped", V5 => "cancelled");
pub type T_ForgeCheckId = crate::brands::port_types_38b7658d735e::T_ForgeCheckId;
crate::named_wire_record!(T_ChangeRequestCheck {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_CheckState,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: Nullable<WireText>,
    #[serde(rename = "workflow", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workflow: Nullable<WireText>,
    #[serde(rename = "startedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedAt: Nullable<WireText>,
    #[serde(rename = "completedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completedAt: Nullable<WireText>,
    #[serde(rename = "rerun", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rerun: Nullable<T_ForgeCheckId>,
});
crate::wire_choices!(T_ChecksRollup, V0 => "none", V1 => "pending", V2 => "success", V3 => "failure");
crate::wire_choices!(T_Mergeability, V0 => "mergeable", V1 => "conflicting", V2 => "unknown");
crate::wire_choices!(T_ReviewDecision, V0 => "approved", V1 => "changes-requested", V2 => "review-required", V3 => "none");
crate::wire_choices!(T_MergeMethod, V0 => "merge", V1 => "squash", V2 => "rebase");
crate::wire_choices!(T_BranchUpdateMethod, V0 => "merge", V1 => "rebase");
crate::wire_choices!(T_ReviewVerdict, V0 => "approved", V1 => "changes-requested", V2 => "commented", V3 => "dismissed");
crate::wire_choices!(N_23_T_ChangeRequestReviewer_f_kind, V0 => "user", V1 => "bot", V2 => "team");
crate::named_wire_record!(T_ChangeRequestReviewer {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_T_ChangeRequestReviewer_f_kind,
    #[serde(rename = "login", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_login: WireText,
    #[serde(rename = "avatarUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_avatarUrl: Nullable<WireText>,
    #[serde(rename = "requested", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requested: bool,
    #[serde(rename = "codeOwner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_codeOwner: bool,
    #[serde(rename = "verdict", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_verdict: Nullable<T_ReviewVerdict>,
    #[serde(rename = "reviewedSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewedSha: Nullable<WireText>,
});
crate::wire_choices!(N_20_T_ChangeRequestIssue_f_state, V0 => "open", V1 => "closed");
crate::named_wire_record!(T_ChangeRequestIssue {
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: T_ForgeRepository,
    #[serde(rename = "number", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_number: WireNumber,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_20_T_ChangeRequestIssue_f_state,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
crate::named_wire_record!(T_ChangeRequestAutoMerge {
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: Nullable<T_MergeMethod>,
    #[serde(rename = "enabledBy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabledBy: Nullable<WireText>,
    #[serde(rename = "canEnable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canEnable: bool,
    #[serde(rename = "canDisable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canDisable: bool,
});
crate::named_wire_record!(T_ChangeRequestSnapshot {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: T_ChangeRequestRef,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_ChangeRequestState,
    #[serde(rename = "draft", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_draft: bool,
    #[serde(rename = "author", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_author: Nullable<WireText>,
    #[serde(rename = "headBranch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headBranch: WireText,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "baseBranch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseBranch: WireText,
    #[serde(rename = "baseSha", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseSha: MaybeMissing<WireText>,
    #[serde(rename = "additions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_additions: WireNumber,
    #[serde(rename = "deletions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deletions: WireNumber,
    #[serde(rename = "mergeability", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeability: T_Mergeability,
    #[serde(rename = "mergeReady", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeReady: bool,
    #[serde(rename = "mergeMethods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeMethods: Vec<T_MergeMethod>,
    #[serde(rename = "autoMerge", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_autoMerge: MaybeMissing<T_ChangeRequestAutoMerge>,
    #[serde(rename = "branchUpdates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branchUpdates: Vec<T_BranchUpdateMethod>,
    #[serde(rename = "reviewDecision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewDecision: T_ReviewDecision,
    #[serde(rename = "reviewers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewers: Vec<T_ChangeRequestReviewer>,
    #[serde(rename = "reviewersTruncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewersTruncated: bool,
    #[serde(rename = "canRequestReviews", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canRequestReviews: bool,
    #[serde(rename = "checks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checks: Vec<T_ChangeRequestCheck>,
    #[serde(rename = "checksRollup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checksRollup: T_ChecksRollup,
    #[serde(rename = "checksTruncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checksTruncated: bool,
    #[serde(rename = "canRerunChecks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canRerunChecks: bool,
    #[serde(rename = "unresolvedThreads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_unresolvedThreads: WireNumber,
    #[serde(rename = "threadsTruncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_threadsTruncated: bool,
    #[serde(rename = "closingIssues", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closingIssues: Vec<T_ChangeRequestIssue>,
    #[serde(rename = "closingIssuesTruncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closingIssuesTruncated: bool,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireText,
    #[serde(rename = "closedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closedAt: Nullable<WireText>,
});
crate::named_wire_record!(T_ChangeRequestBrief {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: T_ChangeRequestRef,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_ChangeRequestState,
    #[serde(rename = "draft", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_draft: bool,
    #[serde(rename = "mergeability", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeability: T_Mergeability,
    #[serde(rename = "reviewDecision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewDecision: T_ReviewDecision,
    #[serde(rename = "checksRollup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checksRollup: T_ChecksRollup,
});
crate::wire_choices!(N_14_T_ForgeFailure_f_code, V0 => "not-found", V1 => "unauthenticated", V2 => "too-large", V3 => "stale", V4 => "rate-limited", V5 => "unsupported", V6 => "unavailable");
crate::named_wire_record!(T_ForgeFailure {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_14_T_ForgeFailure_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(N_18_T_AutoMergeRequest_V0 {
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: True,
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: T_MergeMethod,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
});
crate::named_wire_record!(N_18_T_AutoMergeRequest_V1 {
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: False,
});
crate::tagged_wire_union!(T_AutoMergeRequest, "enabled", bool;
    V0(N_18_T_AutoMergeRequest_V0) => [true],
    V1(N_18_T_AutoMergeRequest_V1) => [false],
);
impl T_AutoMergeRequest {
    pub fn from_true(f_method: T_MergeMethod, f_headSha: WireText) -> Self { Self::V0(N_18_T_AutoMergeRequest_V0 { f_enabled: crate::wire::LiteralBool::<true>, f_method, f_headSha }) }
    pub fn from_false() -> Self { Self::V1(N_18_T_AutoMergeRequest_V1 { f_enabled: crate::wire::LiteralBool::<false> }) }
}
crate::named_wire_record!(T_MergeRequest {
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: T_MergeMethod,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
});
crate::named_wire_record!(T_BranchUpdateRequest {
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: T_BranchUpdateMethod,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
});
crate::named_wire_record!(T_ForgeRerunRequest {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
});
crate::wire_choices!(N_50_N_40_N_23_T_ForgeReviewersRequest_f_reviewers_item_f_kind, V0 => "user", V1 => "bot", V2 => "team");
crate::named_wire_record!(N_40_N_23_T_ForgeReviewersRequest_f_reviewers_item {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_50_N_40_N_23_T_ForgeReviewersRequest_f_reviewers_item_f_kind,
    #[serde(rename = "login", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_login: WireText,
});
crate::named_wire_record!(T_ForgeReviewersRequest {
    #[serde(rename = "reviewers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewers: Vec<N_40_N_23_T_ForgeReviewersRequest_f_reviewers_item>,
});
crate::named_wire_record!(T_ForgeReviewerCandidate {
    #[serde(rename = "login", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_login: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: Nullable<WireText>,
    #[serde(rename = "avatarUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_avatarUrl: Nullable<WireText>,
    #[serde(rename = "suggested", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_suggested: bool,
});
crate::wire_choices!(N_18_T_ForgeLineComment_f_side, V0 => "L", V1 => "R");
crate::named_wire_record!(T_ForgeLineComment {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "side", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_side: N_18_T_ForgeLineComment_f_side,
    #[serde(rename = "startLine", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startLine: WireNumber,
    #[serde(rename = "endLine", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endLine: WireNumber,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
});
crate::wire_choices!(T_ForgeReviewEvent, V0 => "comment", V1 => "approve", V2 => "request-changes");
crate::wire_choices!(N_28_N_20_T_ForgeReviewRequest_V0_f_kind, V0 => "comment");
crate::named_wire_record!(N_20_T_ForgeReviewRequest_V0 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_ForgeReviewRequest_V0_f_kind,
    #[serde(rename = "comment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comment: T_ForgeLineComment,
});
crate::wire_choices!(N_28_N_20_T_ForgeReviewRequest_V1_f_kind, V0 => "review");
crate::named_wire_record!(N_20_T_ForgeReviewRequest_V1 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_ForgeReviewRequest_V1_f_kind,
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: T_ForgeReviewEvent,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "comments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comments: Vec<T_ForgeLineComment>,
});
crate::tagged_wire_union!(T_ForgeReviewRequest, "kind",
    V0(N_20_T_ForgeReviewRequest_V0) => ["comment"],
    V1(N_20_T_ForgeReviewRequest_V1) => ["review"],
);
impl T_ForgeReviewRequest {
    pub fn from_comment(f_headSha: WireText, f_comment: T_ForgeLineComment) -> Self { Self::V0(N_20_T_ForgeReviewRequest_V0 { f_headSha, f_kind: N_28_N_20_T_ForgeReviewRequest_V0_f_kind::V0, f_comment }) }
    pub fn from_review(f_headSha: WireText, f_event: T_ForgeReviewEvent, f_body: WireText, f_comments: Vec<T_ForgeLineComment>) -> Self { Self::V1(N_20_T_ForgeReviewRequest_V1 { f_headSha, f_kind: N_28_N_20_T_ForgeReviewRequest_V1_f_kind::V0, f_event, f_body, f_comments }) }
}
pub type T_ForgeThreadId = crate::brands::port_types_38b7658d735e::T_ForgeThreadId;
pub type T_ForgeCommentId = crate::brands::port_types_38b7658d735e::T_ForgeCommentId;
pub type T_ForgeReviewId = crate::brands::port_types_38b7658d735e::T_ForgeReviewId;
crate::named_wire_record!(T_ForgeAnchor {
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "startLine", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startLine: WireNumber,
    #[serde(rename = "endLine", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endLine: WireNumber,
});
crate::named_wire_record!(T_ForgeCommentAuthor {
    #[serde(rename = "login", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_login: WireText,
    #[serde(rename = "avatarUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_avatarUrl: Nullable<WireText>,
    #[serde(rename = "bot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bot: bool,
});
crate::named_wire_record!(T_ForgeReviewComment {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ForgeCommentId,
    #[serde(rename = "author", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_author: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: bool,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: Nullable<WireText>,
    #[serde(rename = "viewerCanEdit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerCanEdit: bool,
    #[serde(rename = "viewerCanDelete", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerCanDelete: bool,
});
crate::wire_choices!(N_19_T_ForgeReviewThread_f_side, V0 => "L", V1 => "R");
crate::wire_choices!(N_19_T_ForgeReviewThread_f_subject, V0 => "line", V1 => "file");
crate::named_wire_record!(T_ForgeReviewThread {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ForgeThreadId,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "side", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_side: N_19_T_ForgeReviewThread_f_side,
    #[serde(rename = "subject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subject: N_19_T_ForgeReviewThread_f_subject,
    #[serde(rename = "current", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_current: Nullable<T_ForgeAnchor>,
    #[serde(rename = "original", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_original: Nullable<T_ForgeAnchor>,
    #[serde(rename = "diffHunk", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diffHunk: Nullable<WireText>,
    #[serde(rename = "resolved", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resolved: bool,
    #[serde(rename = "viewerCanReply", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerCanReply: bool,
    #[serde(rename = "viewerCanResolve", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerCanResolve: bool,
    #[serde(rename = "comments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comments: Vec<T_ForgeReviewComment>,
});
crate::named_wire_record!(T_ForgePendingReview {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ForgeReviewId,
    #[serde(rename = "comments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comments: WireNumber,
});
crate::named_wire_record!(T_ForgeReviewData {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "viewer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewer: Nullable<WireText>,
    #[serde(rename = "threads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_threads: Vec<T_ForgeReviewThread>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "pendingReview", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pendingReview: Nullable<T_ForgePendingReview>,
    #[serde(rename = "viewerCanReview", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerCanReview: bool,
    #[serde(rename = "reviewEvents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewEvents: Vec<T_ForgeReviewEvent>,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V0_f_kind, V0 => "reply");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V0 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V0_f_kind,
    #[serde(rename = "thread", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_thread: T_ForgeThreadId,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: bool,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V1_f_kind, V0 => "resolve");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V1 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V1_f_kind,
    #[serde(rename = "thread", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_thread: T_ForgeThreadId,
    #[serde(rename = "resolved", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resolved: bool,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V2_f_kind, V0 => "edit-comment");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V2 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V2_f_kind,
    #[serde(rename = "comment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comment: T_ForgeCommentId,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V3_f_kind, V0 => "delete-comment");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V3 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V3_f_kind,
    #[serde(rename = "comment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comment: T_ForgeCommentId,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V4_f_kind, V0 => "add-pending");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V4 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V4_f_kind,
    #[serde(rename = "comment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comment: T_ForgeLineComment,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V5_f_kind, V0 => "submit-pending");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V5 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V5_f_kind,
    #[serde(rename = "review", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_review: T_ForgeReviewId,
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: T_ForgeReviewEvent,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
});
crate::wire_choices!(N_26_N_18_T_ForgeReviewWrite_V6_f_kind, V0 => "discard-pending");
crate::named_wire_record!(N_18_T_ForgeReviewWrite_V6 {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_ForgeReviewWrite_V6_f_kind,
    #[serde(rename = "review", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_review: T_ForgeReviewId,
});
crate::tagged_wire_union!(T_ForgeReviewWrite, "kind",
    V0(N_18_T_ForgeReviewWrite_V0) => ["reply"],
    V1(N_18_T_ForgeReviewWrite_V1) => ["resolve"],
    V2(N_18_T_ForgeReviewWrite_V2) => ["edit-comment"],
    V3(N_18_T_ForgeReviewWrite_V3) => ["delete-comment"],
    V4(N_18_T_ForgeReviewWrite_V4) => ["add-pending"],
    V5(N_18_T_ForgeReviewWrite_V5) => ["submit-pending"],
    V6(N_18_T_ForgeReviewWrite_V6) => ["discard-pending"],
);
impl T_ForgeReviewWrite {
    pub fn from_reply(f_headSha: WireText, f_thread: T_ForgeThreadId, f_body: WireText, f_pending: bool) -> Self { Self::V0(N_18_T_ForgeReviewWrite_V0 { f_headSha, f_kind: N_26_N_18_T_ForgeReviewWrite_V0_f_kind::V0, f_thread, f_body, f_pending }) }
    pub fn from_resolve(f_headSha: WireText, f_thread: T_ForgeThreadId, f_resolved: bool) -> Self { Self::V1(N_18_T_ForgeReviewWrite_V1 { f_headSha, f_kind: N_26_N_18_T_ForgeReviewWrite_V1_f_kind::V0, f_thread, f_resolved }) }
}
crate::named_wire_record!(N_24_T_ForgeReviewWriteResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
});
crate::wire_choices!(N_32_N_24_T_ForgeReviewWriteResult_V1_f_code, V0 => "unsupported", V1 => "stale", V2 => "failed", V3 => "unknown");
crate::named_wire_record!(N_24_T_ForgeReviewWriteResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_32_N_24_T_ForgeReviewWriteResult_V1_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_ForgeReviewWriteResult, "ok", bool;
    V0(N_24_T_ForgeReviewWriteResult_V0) => [true],
    V1(N_24_T_ForgeReviewWriteResult_V1) => [false],
);
impl T_ForgeReviewWriteResult {
    pub fn from_true() -> Self { Self::V0(N_24_T_ForgeReviewWriteResult_V0 { f_ok: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_code: N_32_N_24_T_ForgeReviewWriteResult_V1_f_code, f_message: WireText) -> Self { Self::V1(N_24_T_ForgeReviewWriteResult_V1 { f_ok: crate::wire::LiteralBool::<false>, f_code, f_message }) }
}
crate::named_wire_record!(N_19_T_ForgeReviewResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
crate::wire_choices!(N_27_N_19_T_ForgeReviewResult_V1_f_code, V0 => "unsupported", V1 => "stale", V2 => "failed", V3 => "unknown");
crate::named_wire_record!(N_19_T_ForgeReviewResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_27_N_19_T_ForgeReviewResult_V1_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_ForgeReviewResult, "ok", bool;
    V0(N_19_T_ForgeReviewResult_V0) => [true],
    V1(N_19_T_ForgeReviewResult_V1) => [false],
);
impl T_ForgeReviewResult {
    pub fn from_true(f_url: WireText) -> Self { Self::V0(N_19_T_ForgeReviewResult_V0 { f_ok: crate::wire::LiteralBool::<true>, f_url }) }
    pub fn from_false(f_code: N_27_N_19_T_ForgeReviewResult_V1_f_code, f_message: WireText) -> Self { Self::V1(N_19_T_ForgeReviewResult_V1 { f_ok: crate::wire::LiteralBool::<false>, f_code, f_message }) }
}
crate::wire_choices!(N_20_T_ForgeActionFailure_f_code, V0 => "unauthenticated", V1 => "stale", V2 => "failed", V3 => "unknown");
crate::named_wire_record!(T_ForgeActionFailure {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_20_T_ForgeActionFailure_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_ForgeCommit {
    #[serde(rename = "sha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha: WireText,
    #[serde(rename = "parent", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parent: Nullable<WireText>,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "author", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_author: Nullable<WireText>,
    #[serde(rename = "authoredAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_authoredAt: WireText,
});
crate::named_wire_record!(T_ForgeCommitList {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "commits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commits: Vec<T_ForgeCommit>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::wire_choices!(T_ForgeViewedState, V0 => "viewed", V1 => "unviewed", V2 => "dismissed");
crate::named_wire_record!(T_ForgeViewedFiles {
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: crate::wire::WireMap<T_ForgeViewedState>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_ForgeViewedRequest {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "viewed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewed: bool,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
});
crate::wire_choices!(T_ForgeViewerFilter, V0 => "review-requested", V1 => "authored", V2 => "involved");
crate::named_wire_record!(N_36_N_18_T_ForgeViewerQuery_f_repository_present {
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_ForgeViewerQuery {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "filter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filter: T_ForgeViewerFilter,
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: Nullable<N_36_N_18_T_ForgeViewerQuery_f_repository_present>,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
});
crate::named_wire_record!(T_ChangeRequestViewerReview {
    #[serde(rename = "verdict", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_verdict: T_ReviewVerdict,
    #[serde(rename = "reviewedSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewedSha: Nullable<WireText>,
});
crate::named_wire_record!(N_43_N_22_T_ChangeRequestSummary_f_viewerRequest_present {
    #[serde(rename = "team", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_team: Nullable<WireText>,
});
crate::named_wire_record!(T_ChangeRequestSummary {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: T_ChangeRequestRef,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "draft", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_draft: bool,
    #[serde(rename = "author", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_author: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "headSha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headSha: WireText,
    #[serde(rename = "checksRollup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checksRollup: T_ChecksRollup,
    #[serde(rename = "reviewDecision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewDecision: T_ReviewDecision,
    #[serde(rename = "viewerReview", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerReview: Nullable<T_ChangeRequestViewerReview>,
    #[serde(rename = "viewerRequest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerRequest: Nullable<N_43_N_22_T_ChangeRequestSummary_f_viewerRequest_present>,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireText,
});
crate::named_wire_record!(T_ForgeViewerList {
    #[serde(rename = "viewer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewer: WireText,
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_ChangeRequestSummary>,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::named_wire_record!(T_ChangeRequestLabel {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "color", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_color: Nullable<WireText>,
});
crate::named_wire_record!(T_ChangeRequestDescription {
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "labels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_labels: Vec<T_ChangeRequestLabel>,
    #[serde(rename = "labelsTruncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_labelsTruncated: bool,
    #[serde(rename = "images", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_images: crate::wire::WireMap<WireText>,
    #[serde(rename = "imagesExpireAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_imagesExpireAt: Nullable<WireText>,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V0_f_kind, V0 => "comment");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V0 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V0_f_kind,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: Nullable<WireText>,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V1_f_kind, V0 => "review");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V1 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V1_f_kind,
    #[serde(rename = "verdict", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_verdict: T_ReviewVerdict,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: WireText,
    #[serde(rename = "comments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_comments: WireNumber,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: Nullable<WireText>,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V2_f_kind, V0 => "commit");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V2 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V2_f_kind,
    #[serde(rename = "sha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V3_f_kind, V0 => "merged", V1 => "closed", V2 => "reopened", V3 => "ready-for-review", V4 => "converted-to-draft", V5 => "force-pushed");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V3 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V3_f_kind,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V4_f_kind, V0 => "auto-merge-enabled", V1 => "auto-merge-disabled");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V4 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V4_f_kind,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V5_f_kind, V0 => "review-requested");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V5 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V5_f_kind,
    #[serde(rename = "reviewer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewer: Nullable<WireText>,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V6_f_kind, V0 => "renamed");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V6 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V6_f_kind,
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: WireText,
    #[serde(rename = "to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_to: WireText,
});
crate::wire_choices!(N_35_N_27_T_ChangeRequestActivityItem_V7_f_kind, V0 => "other");
crate::named_wire_record!(N_27_T_ChangeRequestActivityItem_V7 {
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: Nullable<T_ForgeCommentAuthor>,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_ChangeRequestActivityItem_V7_f_kind,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::tagged_wire_union!(T_ChangeRequestActivityItem, "kind",
    V0(N_27_T_ChangeRequestActivityItem_V0) => ["comment"],
    V1(N_27_T_ChangeRequestActivityItem_V1) => ["review"],
    V2(N_27_T_ChangeRequestActivityItem_V2) => ["commit"],
    V3(N_27_T_ChangeRequestActivityItem_V3) => ["merged", "closed", "reopened", "ready-for-review", "converted-to-draft", "force-pushed"],
    V4(N_27_T_ChangeRequestActivityItem_V4) => ["auto-merge-enabled", "auto-merge-disabled"],
    V5(N_27_T_ChangeRequestActivityItem_V5) => ["review-requested"],
    V6(N_27_T_ChangeRequestActivityItem_V6) => ["renamed"],
    V7(N_27_T_ChangeRequestActivityItem_V7) => ["other"],
);
impl T_ChangeRequestActivityItem {
    pub fn from_comment(f_at: WireText, f_actor: Nullable<T_ForgeCommentAuthor>, f_body: WireText, f_url: Nullable<WireText>) -> Self { Self::V0(N_27_T_ChangeRequestActivityItem_V0 { f_at, f_actor, f_kind: N_35_N_27_T_ChangeRequestActivityItem_V0_f_kind::V0, f_body, f_url }) }
    pub fn from_review(f_at: WireText, f_actor: Nullable<T_ForgeCommentAuthor>, f_verdict: T_ReviewVerdict, f_body: WireText, f_comments: WireNumber, f_url: Nullable<WireText>) -> Self { Self::V1(N_27_T_ChangeRequestActivityItem_V1 { f_at, f_actor, f_kind: N_35_N_27_T_ChangeRequestActivityItem_V1_f_kind::V0, f_verdict, f_body, f_comments, f_url }) }
    pub fn from_commit(f_at: WireText, f_actor: Nullable<T_ForgeCommentAuthor>, f_sha: WireText, f_title: WireText) -> Self { Self::V2(N_27_T_ChangeRequestActivityItem_V2 { f_at, f_actor, f_kind: N_35_N_27_T_ChangeRequestActivityItem_V2_f_kind::V0, f_sha, f_title }) }
    pub fn from_renamed(f_at: WireText, f_actor: Nullable<T_ForgeCommentAuthor>, f_from: WireText, f_to: WireText) -> Self { Self::V6(N_27_T_ChangeRequestActivityItem_V6 { f_at, f_actor, f_kind: N_35_N_27_T_ChangeRequestActivityItem_V6_f_kind::V0, f_from, f_to }) }
    pub fn from_other(f_at: WireText, f_actor: Nullable<T_ForgeCommentAuthor>, f_text: WireText) -> Self { Self::V7(N_27_T_ChangeRequestActivityItem_V7 { f_at, f_actor, f_kind: N_35_N_27_T_ChangeRequestActivityItem_V7_f_kind::V0, f_text }) }
}
crate::named_wire_record!(T_ChangeRequestActivity {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_ChangeRequestActivityItem>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "viewerCanComment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerCanComment: bool,
});
crate::wire_choices!(N_16_T_ForgeReadiness_f_state, V0 => "ready", V1 => "unauthenticated", V2 => "unavailable");
crate::named_wire_record!(N_30_N_16_T_ForgeReadiness_f_signIn_present {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
});
crate::named_wire_record!(T_ForgeReadiness {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_16_T_ForgeReadiness_f_state,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: Nullable<WireText>,
    #[serde(rename = "signIn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signIn: Nullable<N_30_N_16_T_ForgeReadiness_f_signIn_present>,
});
crate::wire_choices!(T_ChangeRequestNoun, V0 => "pull-request", V1 => "merge-request");
crate::named_wire_record!(T_ForgeDescription {
    #[serde(rename = "forge", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_forge: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "changeRequestNoun", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changeRequestNoun: T_ChangeRequestNoun,
});
crate::named_wire_record!(T_ChangeRequestWatchOptions {
    #[serde(rename = "maxAgeMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxAgeMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ChangeRequestKnownState {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_ChangeRequestState,
    #[serde(rename = "mergeability", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeability: T_Mergeability,
    #[serde(rename = "checksRollup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checksRollup: T_ChecksRollup,
    #[serde(rename = "fetchedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fetchedAt: WireNumber,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "activeIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activeIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "idleIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_idleIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxBackoffMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxBackoffMs: MaybeMissing<WireNumber>,
    #[serde(rename = "fetchTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fetchTimeoutMs: MaybeMissing<WireNumber>,
});
