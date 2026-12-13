#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ViewerEndpointClass {
    #[serde(rename = "reader-global-read")] V_reader_global_read,
    #[serde(rename = "reader-session-read")] V_reader_session_read,
    #[serde(rename = "reader-workspace-read")] V_reader_workspace_read,
    #[serde(rename = "reader-session-input")] V_reader_session_input,
    #[serde(rename = "reader-fork")] V_reader_fork,
    #[serde(rename = "reader-child-rename")] V_reader_child_rename,
    #[serde(rename = "always-allowed")] V_always_allowed,
    #[serde(rename = "plugin-offered")] V_plugin_offered,
    #[serde(rename = "owner-only")] V_owner_only,
}
impl T_ViewerEndpointClass {
    pub const ALL: &'static [Self] = &[Self::V_reader_global_read, Self::V_reader_session_read, Self::V_reader_workspace_read, Self::V_reader_session_input, Self::V_reader_fork, Self::V_reader_child_rename, Self::V_always_allowed, Self::V_plugin_offered, Self::V_owner_only];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_reader_global_read => "reader-global-read",
            Self::V_reader_session_read => "reader-session-read",
            Self::V_reader_workspace_read => "reader-workspace-read",
            Self::V_reader_session_input => "reader-session-input",
            Self::V_reader_fork => "reader-fork",
            Self::V_reader_child_rename => "reader-child-rename",
            Self::V_always_allowed => "always-allowed",
            Self::V_plugin_offered => "plugin-offered",
            Self::V_owner_only => "owner-only",
        }
    }
}
