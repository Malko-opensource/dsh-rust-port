#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_JobErrorCode {
    #[serde(rename = "JOB_CONTROLLER_UNAVAILABLE")] V_JOB_CONTROLLER_UNAVAILABLE,
    #[serde(rename = "JOB_NOT_FOUND")] V_JOB_NOT_FOUND,
    #[serde(rename = "JOB_FOREIGN_SESSION")] V_JOB_FOREIGN_SESSION,
    #[serde(rename = "JOB_OWNER_NOT_LIVE")] V_JOB_OWNER_NOT_LIVE,
    #[serde(rename = "JOB_OWNER_REGISTRY_UNAVAILABLE")] V_JOB_OWNER_REGISTRY_UNAVAILABLE,
    #[serde(rename = "JOB_LIMIT_REACHED")] V_JOB_LIMIT_REACHED,
}
impl T_JobErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_JOB_CONTROLLER_UNAVAILABLE, Self::V_JOB_NOT_FOUND, Self::V_JOB_FOREIGN_SESSION, Self::V_JOB_OWNER_NOT_LIVE, Self::V_JOB_OWNER_REGISTRY_UNAVAILABLE, Self::V_JOB_LIMIT_REACHED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_JOB_CONTROLLER_UNAVAILABLE => "JOB_CONTROLLER_UNAVAILABLE",
            Self::V_JOB_NOT_FOUND => "JOB_NOT_FOUND",
            Self::V_JOB_FOREIGN_SESSION => "JOB_FOREIGN_SESSION",
            Self::V_JOB_OWNER_NOT_LIVE => "JOB_OWNER_NOT_LIVE",
            Self::V_JOB_OWNER_REGISTRY_UNAVAILABLE => "JOB_OWNER_REGISTRY_UNAVAILABLE",
            Self::V_JOB_LIMIT_REACHED => "JOB_LIMIT_REACHED",
        }
    }
}
