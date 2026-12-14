#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ViewerSessionMode {
    #[serde(rename = "view")] V_view,
    #[serde(rename = "write")] V_write,
}
impl T_ViewerSessionMode {
    pub const ALL: &'static [Self] = &[Self::V_view, Self::V_write];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_view => "view",
            Self::V_write => "write",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForkRefusal {
    #[serde(rename = "share-not-found")] V_share_not_found,
    #[serde(rename = "share-stopped")] V_share_stopped,
    #[serde(rename = "share-expired")] V_share_expired,
    #[serde(rename = "fork-not-permitted")] V_fork_not_permitted,
    #[serde(rename = "viewer-not-authorized")] V_viewer_not_authorized,
    #[serde(rename = "source-session-mismatch")] V_source_session_mismatch,
}
impl T_ForkRefusal {
    pub const ALL: &'static [Self] = &[Self::V_share_not_found, Self::V_share_stopped, Self::V_share_expired, Self::V_fork_not_permitted, Self::V_viewer_not_authorized, Self::V_source_session_mismatch];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_share_not_found => "share-not-found",
            Self::V_share_stopped => "share-stopped",
            Self::V_share_expired => "share-expired",
            Self::V_fork_not_permitted => "fork-not-permitted",
            Self::V_viewer_not_authorized => "viewer-not-authorized",
            Self::V_source_session_mismatch => "source-session-mismatch",
        }
    }
}
