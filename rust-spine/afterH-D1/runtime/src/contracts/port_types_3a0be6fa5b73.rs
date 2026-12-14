#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TeamMemberPhase {
    #[serde(rename = "provisioning")] V_provisioning,
    #[serde(rename = "active")] V_active,
    #[serde(rename = "failed")] V_failed,
}
impl T_TeamMemberPhase {
    pub const ALL: &'static [Self] = &[Self::V_provisioning, Self::V_active, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_provisioning => "provisioning",
            Self::V_active => "active",
            Self::V_failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TeamTaskStatus {
    #[serde(rename = "pending")] V_pending,
    #[serde(rename = "in_progress")] V_in_progress,
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "deleted")] V_deleted,
}
impl T_TeamTaskStatus {
    pub const ALL: &'static [Self] = &[Self::V_pending, Self::V_in_progress, Self::V_completed, Self::V_deleted];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pending => "pending",
            Self::V_in_progress => "in_progress",
            Self::V_completed => "completed",
            Self::V_deleted => "deleted",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TeamTaskAction {
    #[serde(rename = "claim")] V_claim,
    #[serde(rename = "release")] V_release,
    #[serde(rename = "edit")] V_edit,
    #[serde(rename = "set_dependencies")] V_set_dependencies,
    #[serde(rename = "complete")] V_complete,
    #[serde(rename = "reopen")] V_reopen,
    #[serde(rename = "reassign")] V_reassign,
    #[serde(rename = "delete")] V_delete,
}
impl T_TeamTaskAction {
    pub const ALL: &'static [Self] = &[Self::V_claim, Self::V_release, Self::V_edit, Self::V_set_dependencies, Self::V_complete, Self::V_reopen, Self::V_reassign, Self::V_delete];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_claim => "claim",
            Self::V_release => "release",
            Self::V_edit => "edit",
            Self::V_set_dependencies => "set_dependencies",
            Self::V_complete => "complete",
            Self::V_reopen => "reopen",
            Self::V_reassign => "reassign",
            Self::V_delete => "delete",
        }
    }
}
