#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DetailFailureReason {
    #[serde(rename = "too-large")] V_too_large,
    #[serde(rename = "network")] V_network,
    #[serde(rename = "denied")] V_denied,
    #[serde(rename = "git-unavailable")] V_git_unavailable,
    #[serde(rename = "invalid")] V_invalid,
}
impl T_DetailFailureReason {
    pub const ALL: &'static [Self] = &[Self::V_too_large, Self::V_network, Self::V_denied, Self::V_git_unavailable, Self::V_invalid];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_too_large => "too-large",
            Self::V_network => "network",
            Self::V_denied => "denied",
            Self::V_git_unavailable => "git-unavailable",
            Self::V_invalid => "invalid",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_NpmFileSource {
    #[serde(rename = "jsdelivr")] V_jsdelivr,
    #[serde(rename = "unpkg")] V_unpkg,
    #[serde(rename = "npmmirror")] V_npmmirror,
}
impl T_NpmFileSource {
    pub const ALL: &'static [Self] = &[Self::V_jsdelivr, Self::V_unpkg, Self::V_npmmirror];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_jsdelivr => "jsdelivr",
            Self::V_unpkg => "unpkg",
            Self::V_npmmirror => "npmmirror",
        }
    }
}
