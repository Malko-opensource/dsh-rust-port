#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForkToolRefusal {
    #[serde(rename = "fork-ceiling-uninstalled")] V_fork_ceiling_uninstalled,
    #[serde(rename = "fork-tool-not-permitted")] V_fork_tool_not_permitted,
    #[serde(rename = "fork-child-mismatch")] V_fork_child_mismatch,
    #[serde(rename = "fork-path-outside-workspace")] V_fork_path_outside_workspace,
    #[serde(rename = "fork-paths-unknown")] V_fork_paths_unknown,
}
impl T_ForkToolRefusal {
    pub const ALL: &'static [Self] = &[Self::V_fork_ceiling_uninstalled, Self::V_fork_tool_not_permitted, Self::V_fork_child_mismatch, Self::V_fork_path_outside_workspace, Self::V_fork_paths_unknown];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_fork_ceiling_uninstalled => "fork-ceiling-uninstalled",
            Self::V_fork_tool_not_permitted => "fork-tool-not-permitted",
            Self::V_fork_child_mismatch => "fork-child-mismatch",
            Self::V_fork_path_outside_workspace => "fork-path-outside-workspace",
            Self::V_fork_paths_unknown => "fork-paths-unknown",
        }
    }
}
