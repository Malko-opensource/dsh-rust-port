#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionMessageErrorCode {
    #[serde(rename = "SESSION_MESSAGE_SELF")] V_SESSION_MESSAGE_SELF,
    #[serde(rename = "SESSION_MESSAGE_ARCHIVED")] V_SESSION_MESSAGE_ARCHIVED,
    #[serde(rename = "SESSION_MESSAGE_SUBAGENT_OWNED")] V_SESSION_MESSAGE_SUBAGENT_OWNED,
}
impl T_SessionMessageErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SESSION_MESSAGE_SELF, Self::V_SESSION_MESSAGE_ARCHIVED, Self::V_SESSION_MESSAGE_SUBAGENT_OWNED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SESSION_MESSAGE_SELF => "SESSION_MESSAGE_SELF",
            Self::V_SESSION_MESSAGE_ARCHIVED => "SESSION_MESSAGE_ARCHIVED",
            Self::V_SESSION_MESSAGE_SUBAGENT_OWNED => "SESSION_MESSAGE_SUBAGENT_OWNED",
        }
    }
}
