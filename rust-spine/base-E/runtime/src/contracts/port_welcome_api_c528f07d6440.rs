#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WelcomeNotice {
    #[serde(rename = "session-expired")] V_session_expired,
}
impl T_WelcomeNotice {
    pub const ALL: &'static [Self] = &[Self::V_session_expired];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_session_expired => "session-expired",
        }
    }
}
