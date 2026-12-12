#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OnboardingStep {
    #[serde(rename = "welcome")] V_welcome,
    #[serde(rename = "credit")] V_credit,
    #[serde(rename = "purpose")] V_purpose,
    #[serde(rename = "process")] V_process,
    #[serde(rename = "done")] V_done,
}
impl T_OnboardingStep {
    pub const ALL: &'static [Self] = &[Self::V_welcome, Self::V_credit, Self::V_purpose, Self::V_process, Self::V_done];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_welcome => "welcome",
            Self::V_credit => "credit",
            Self::V_purpose => "purpose",
            Self::V_process => "process",
            Self::V_done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OnboardingPurpose {
    #[serde(rename = "office")] V_office,
    #[serde(rename = "development")] V_development,
    #[serde(rename = "both")] V_both,
}
impl T_OnboardingPurpose {
    pub const ALL: &'static [Self] = &[Self::V_office, Self::V_development, Self::V_both];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_office => "office",
            Self::V_development => "development",
            Self::V_both => "both",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OnboardingProcess {
    #[serde(rename = "compact")] V_compact,
    #[serde(rename = "standard")] V_standard,
    #[serde(rename = "detailed")] V_detailed,
}
impl T_OnboardingProcess {
    pub const ALL: &'static [Self] = &[Self::V_compact, Self::V_standard, Self::V_detailed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_compact => "compact",
            Self::V_standard => "standard",
            Self::V_detailed => "detailed",
        }
    }
}
