#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LiveshareCapability {
    #[serde(rename = "session-mode")] V_session_mode,
    #[serde(rename = "fork")] V_fork,
    #[serde(rename = "acl-subjects")] V_acl_subjects,
    #[serde(rename = "expiry")] V_expiry,
    #[serde(rename = "owner-credential")] V_owner_credential,
    #[serde(rename = "scoped-rpc-response")] V_scoped_rpc_response,
    #[serde(rename = "unsupported-frame-refusal")] V_unsupported_frame_refusal,
    #[serde(rename = "share-access-state")] V_share_access_state,
    #[serde(rename = "actor-credential")] V_actor_credential,
    #[serde(rename = "direct-connection")] V_direct_connection,
}
impl T_LiveshareCapability {
    pub const ALL: &'static [Self] = &[Self::V_session_mode, Self::V_fork, Self::V_acl_subjects, Self::V_expiry, Self::V_owner_credential, Self::V_scoped_rpc_response, Self::V_unsupported_frame_refusal, Self::V_share_access_state, Self::V_actor_credential, Self::V_direct_connection];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_session_mode => "session-mode",
            Self::V_fork => "fork",
            Self::V_acl_subjects => "acl-subjects",
            Self::V_expiry => "expiry",
            Self::V_owner_credential => "owner-credential",
            Self::V_scoped_rpc_response => "scoped-rpc-response",
            Self::V_unsupported_frame_refusal => "unsupported-frame-refusal",
            Self::V_share_access_state => "share-access-state",
            Self::V_actor_credential => "actor-credential",
            Self::V_direct_connection => "direct-connection",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LiveshareOwnerPlatform {
    #[serde(rename = "macos")] V_macos,
    #[serde(rename = "windows")] V_windows,
    #[serde(rename = "linux")] V_linux,
}
impl T_LiveshareOwnerPlatform {
    pub const ALL: &'static [Self] = &[Self::V_macos, Self::V_windows, Self::V_linux];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_macos => "macos",
            Self::V_windows => "windows",
            Self::V_linux => "linux",
        }
    }
}
