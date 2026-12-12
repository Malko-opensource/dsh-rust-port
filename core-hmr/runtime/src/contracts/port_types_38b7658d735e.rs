#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ChangeRequestState {
    #[serde(rename = "open")] V_open,
    #[serde(rename = "closed")] V_closed,
    #[serde(rename = "merged")] V_merged,
}
impl T_ChangeRequestState {
    pub const ALL: &'static [Self] = &[Self::V_open, Self::V_closed, Self::V_merged];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_open => "open",
            Self::V_closed => "closed",
            Self::V_merged => "merged",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CheckState {
    #[serde(rename = "pending")] V_pending,
    #[serde(rename = "success")] V_success,
    #[serde(rename = "failure")] V_failure,
    #[serde(rename = "neutral")] V_neutral,
    #[serde(rename = "skipped")] V_skipped,
    #[serde(rename = "cancelled")] V_cancelled,
}
impl T_CheckState {
    pub const ALL: &'static [Self] = &[Self::V_pending, Self::V_success, Self::V_failure, Self::V_neutral, Self::V_skipped, Self::V_cancelled];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pending => "pending",
            Self::V_success => "success",
            Self::V_failure => "failure",
            Self::V_neutral => "neutral",
            Self::V_skipped => "skipped",
            Self::V_cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ChecksRollup {
    #[serde(rename = "none")] V_none,
    #[serde(rename = "pending")] V_pending,
    #[serde(rename = "success")] V_success,
    #[serde(rename = "failure")] V_failure,
}
impl T_ChecksRollup {
    pub const ALL: &'static [Self] = &[Self::V_none, Self::V_pending, Self::V_success, Self::V_failure];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_none => "none",
            Self::V_pending => "pending",
            Self::V_success => "success",
            Self::V_failure => "failure",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_Mergeability {
    #[serde(rename = "mergeable")] V_mergeable,
    #[serde(rename = "conflicting")] V_conflicting,
    #[serde(rename = "unknown")] V_unknown,
}
impl T_Mergeability {
    pub const ALL: &'static [Self] = &[Self::V_mergeable, Self::V_conflicting, Self::V_unknown];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_mergeable => "mergeable",
            Self::V_conflicting => "conflicting",
            Self::V_unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ReviewDecision {
    #[serde(rename = "approved")] V_approved,
    #[serde(rename = "changes-requested")] V_changes_requested,
    #[serde(rename = "review-required")] V_review_required,
    #[serde(rename = "none")] V_none,
}
impl T_ReviewDecision {
    pub const ALL: &'static [Self] = &[Self::V_approved, Self::V_changes_requested, Self::V_review_required, Self::V_none];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_approved => "approved",
            Self::V_changes_requested => "changes-requested",
            Self::V_review_required => "review-required",
            Self::V_none => "none",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MergeMethod {
    #[serde(rename = "merge")] V_merge,
    #[serde(rename = "squash")] V_squash,
    #[serde(rename = "rebase")] V_rebase,
}
impl T_MergeMethod {
    pub const ALL: &'static [Self] = &[Self::V_merge, Self::V_squash, Self::V_rebase];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_merge => "merge",
            Self::V_squash => "squash",
            Self::V_rebase => "rebase",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BranchUpdateMethod {
    #[serde(rename = "merge")] V_merge,
    #[serde(rename = "rebase")] V_rebase,
}
impl T_BranchUpdateMethod {
    pub const ALL: &'static [Self] = &[Self::V_merge, Self::V_rebase];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_merge => "merge",
            Self::V_rebase => "rebase",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ReviewVerdict {
    #[serde(rename = "approved")] V_approved,
    #[serde(rename = "changes-requested")] V_changes_requested,
    #[serde(rename = "commented")] V_commented,
    #[serde(rename = "dismissed")] V_dismissed,
}
impl T_ReviewVerdict {
    pub const ALL: &'static [Self] = &[Self::V_approved, Self::V_changes_requested, Self::V_commented, Self::V_dismissed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_approved => "approved",
            Self::V_changes_requested => "changes-requested",
            Self::V_commented => "commented",
            Self::V_dismissed => "dismissed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeReviewEvent {
    #[serde(rename = "comment")] V_comment,
    #[serde(rename = "approve")] V_approve,
    #[serde(rename = "request-changes")] V_request_changes,
}
impl T_ForgeReviewEvent {
    pub const ALL: &'static [Self] = &[Self::V_comment, Self::V_approve, Self::V_request_changes];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_comment => "comment",
            Self::V_approve => "approve",
            Self::V_request_changes => "request-changes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeViewedState {
    #[serde(rename = "viewed")] V_viewed,
    #[serde(rename = "unviewed")] V_unviewed,
    #[serde(rename = "dismissed")] V_dismissed,
}
impl T_ForgeViewedState {
    pub const ALL: &'static [Self] = &[Self::V_viewed, Self::V_unviewed, Self::V_dismissed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_viewed => "viewed",
            Self::V_unviewed => "unviewed",
            Self::V_dismissed => "dismissed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeViewerFilter {
    #[serde(rename = "review-requested")] V_review_requested,
    #[serde(rename = "authored")] V_authored,
    #[serde(rename = "involved")] V_involved,
}
impl T_ForgeViewerFilter {
    pub const ALL: &'static [Self] = &[Self::V_review_requested, Self::V_authored, Self::V_involved];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_review_requested => "review-requested",
            Self::V_authored => "authored",
            Self::V_involved => "involved",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ChangeRequestNoun {
    #[serde(rename = "pull-request")] V_pull_request,
    #[serde(rename = "merge-request")] V_merge_request,
}
impl T_ChangeRequestNoun {
    pub const ALL: &'static [Self] = &[Self::V_pull_request, Self::V_merge_request];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pull_request => "pull-request",
            Self::V_merge_request => "merge-request",
        }
    }
}
