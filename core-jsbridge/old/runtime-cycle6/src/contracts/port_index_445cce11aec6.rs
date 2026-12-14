#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SandboxMode {
    #[serde(rename = "read-only")] V_read_only,
    #[serde(rename = "workspace-write")] V_workspace_write,
    #[serde(rename = "danger-full-access")] V_danger_full_access,
}
impl T_SandboxMode {
    pub const ALL: &'static [Self] = &[Self::V_read_only, Self::V_workspace_write, Self::V_danger_full_access];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_read_only => "read-only",
            Self::V_workspace_write => "workspace-write",
            Self::V_danger_full_access => "danger-full-access",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SandboxEnforcement {
    #[serde(rename = "full")] V_full,
    #[serde(rename = "partial")] V_partial,
}
impl T_SandboxEnforcement {
    pub const ALL: &'static [Self] = &[Self::V_full, Self::V_partial];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_full => "full",
            Self::V_partial => "partial",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SandboxPreparationErrorCode {
    #[serde(rename = "SANDBOX_PREPARATION_FAILED")] V_SANDBOX_PREPARATION_FAILED,
    #[serde(rename = "SANDBOX_INVALID_TEMP_ROOT")] V_SANDBOX_INVALID_TEMP_ROOT,
}
impl T_SandboxPreparationErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SANDBOX_PREPARATION_FAILED, Self::V_SANDBOX_INVALID_TEMP_ROOT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SANDBOX_PREPARATION_FAILED => "SANDBOX_PREPARATION_FAILED",
            Self::V_SANDBOX_INVALID_TEMP_ROOT => "SANDBOX_INVALID_TEMP_ROOT",
        }
    }
}
