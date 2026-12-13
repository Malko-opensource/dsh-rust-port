#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SnapshotProfile {
    #[serde(rename = "headless")] V_headless,
    #[serde(rename = "sdk")] V_sdk,
    #[serde(rename = "sdk-minimal")] V_sdk_minimal,
    #[serde(rename = "acp")] V_acp,
    #[serde(rename = "web")] V_web,
}
impl T_SnapshotProfile {
    pub const ALL: &'static [Self] = &[Self::V_headless, Self::V_sdk, Self::V_sdk_minimal, Self::V_acp, Self::V_web];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_headless => "headless",
            Self::V_sdk => "sdk",
            Self::V_sdk_minimal => "sdk-minimal",
            Self::V_acp => "acp",
            Self::V_web => "web",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SnapshotRecording {
    #[serde(rename = "live")] V_live,
    #[serde(rename = "authored")] V_authored,
}
impl T_SnapshotRecording {
    pub const ALL: &'static [Self] = &[Self::V_live, Self::V_authored];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_live => "live",
            Self::V_authored => "authored",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SnapshotPlatform {
    #[serde(rename = "posix")] V_posix,
    #[serde(rename = "pwsh")] V_pwsh,
}
impl T_SnapshotPlatform {
    pub const ALL: &'static [Self] = &[Self::V_posix, Self::V_pwsh];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_posix => "posix",
            Self::V_pwsh => "pwsh",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SnapshotPermission {
    #[serde(rename = "read-only")] V_read_only,
    #[serde(rename = "workspace-write")] V_workspace_write,
    #[serde(rename = "danger-full-access")] V_danger_full_access,
}
impl T_SnapshotPermission {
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
pub enum T_SnapshotSessionFormatCoverage {
    #[serde(rename = "multi-hop")] V_multi_hop,
    #[serde(rename = "packed-row")] V_packed_row,
    #[serde(rename = "retry-failure")] V_retry_failure,
    #[serde(rename = "shipped-profile")] V_shipped_profile,
    #[serde(rename = "adjacent-migration")] V_adjacent_migration,
    #[serde(rename = "retired-tools")] V_retired_tools,
}
impl T_SnapshotSessionFormatCoverage {
    pub const ALL: &'static [Self] = &[Self::V_multi_hop, Self::V_packed_row, Self::V_retry_failure, Self::V_shipped_profile, Self::V_adjacent_migration, Self::V_retired_tools];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_multi_hop => "multi-hop",
            Self::V_packed_row => "packed-row",
            Self::V_retry_failure => "retry-failure",
            Self::V_shipped_profile => "shipped-profile",
            Self::V_adjacent_migration => "adjacent-migration",
            Self::V_retired_tools => "retired-tools",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SnapshotSessionWriteMode {
    #[serde(rename = "replay")] V_replay,
    #[serde(rename = "record")] V_record,
    #[serde(rename = "refresh")] V_refresh,
}
impl T_SnapshotSessionWriteMode {
    pub const ALL: &'static [Self] = &[Self::V_replay, Self::V_record, Self::V_refresh];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_replay => "replay",
            Self::V_record => "record",
            Self::V_refresh => "refresh",
        }
    }
}
