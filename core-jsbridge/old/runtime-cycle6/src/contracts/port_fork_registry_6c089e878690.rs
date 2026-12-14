#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForkPromptRefusal {
    #[serde(rename = "fork-unknown-child")] V_fork_unknown_child,
    #[serde(rename = "fork-viewer-mismatch")] V_fork_viewer_mismatch,
    #[serde(rename = "fork-source-revoked")] V_fork_source_revoked,
    #[serde(rename = "fork-ceiling-uninstalled")] V_fork_ceiling_uninstalled,
    #[serde(rename = "fork-prepare-failed")] V_fork_prepare_failed,
}
impl T_ForkPromptRefusal {
    pub const ALL: &'static [Self] = &[Self::V_fork_unknown_child, Self::V_fork_viewer_mismatch, Self::V_fork_source_revoked, Self::V_fork_ceiling_uninstalled, Self::V_fork_prepare_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_fork_unknown_child => "fork-unknown-child",
            Self::V_fork_viewer_mismatch => "fork-viewer-mismatch",
            Self::V_fork_source_revoked => "fork-source-revoked",
            Self::V_fork_ceiling_uninstalled => "fork-ceiling-uninstalled",
            Self::V_fork_prepare_failed => "fork-prepare-failed",
        }
    }
}
