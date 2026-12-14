#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OpenInAppLaunchOutcome {
    #[serde(rename = "launched")] V_launched,
    #[serde(rename = "missing")] V_missing,
    #[serde(rename = "failed")] V_failed,
}
impl T_OpenInAppLaunchOutcome {
    pub const ALL: &'static [Self] = &[Self::V_launched, Self::V_missing, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_launched => "launched",
            Self::V_missing => "missing",
            Self::V_failed => "failed",
        }
    }
}
