#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FailLoudEvent {
    #[serde(rename = "unhandledRejection")] V_unhandledRejection,
    #[serde(rename = "uncaughtException")] V_uncaughtException,
}
impl T_FailLoudEvent {
    pub const ALL: &'static [Self] = &[Self::V_unhandledRejection, Self::V_uncaughtException];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_unhandledRejection => "unhandledRejection",
            Self::V_uncaughtException => "uncaughtException",
        }
    }
}
