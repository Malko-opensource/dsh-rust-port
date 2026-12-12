#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SpeechPreparationStepKind {
    #[serde(rename = "check")] V_check,
    #[serde(rename = "model")] V_model,
    #[serde(rename = "vad")] V_vad,
    #[serde(rename = "verify")] V_verify,
    #[serde(rename = "load")] V_load,
}
impl T_SpeechPreparationStepKind {
    pub const ALL: &'static [Self] = &[Self::V_check, Self::V_model, Self::V_vad, Self::V_verify, Self::V_load];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_check => "check",
            Self::V_model => "model",
            Self::V_vad => "vad",
            Self::V_verify => "verify",
            Self::V_load => "load",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SpeechUnavailableReason {
    #[serde(rename = "sign-in-required")] V_sign_in_required,
}
impl T_SpeechUnavailableReason {
    pub const ALL: &'static [Self] = &[Self::V_sign_in_required];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sign_in_required => "sign-in-required",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SpeechAutomaticChoice {
    #[serde(rename = "auto")] V_auto,
}
impl T_SpeechAutomaticChoice {
    pub const ALL: &'static [Self] = &[Self::V_auto];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_auto => "auto",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SpeechFailureCode {
    #[serde(rename = "sign-in-required")] V_sign_in_required,
    #[serde(rename = "api-key-invalid")] V_api_key_invalid,
    #[serde(rename = "rate-limited")] V_rate_limited,
    #[serde(rename = "quota-exceeded")] V_quota_exceeded,
    #[serde(rename = "service-unavailable")] V_service_unavailable,
    #[serde(rename = "invalid-audio")] V_invalid_audio,
    #[serde(rename = "timeout")] V_timeout,
    #[serde(rename = "service-error")] V_service_error,
}
impl T_SpeechFailureCode {
    pub const ALL: &'static [Self] = &[Self::V_sign_in_required, Self::V_api_key_invalid, Self::V_rate_limited, Self::V_quota_exceeded, Self::V_service_unavailable, Self::V_invalid_audio, Self::V_timeout, Self::V_service_error];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sign_in_required => "sign-in-required",
            Self::V_api_key_invalid => "api-key-invalid",
            Self::V_rate_limited => "rate-limited",
            Self::V_quota_exceeded => "quota-exceeded",
            Self::V_service_unavailable => "service-unavailable",
            Self::V_invalid_audio => "invalid-audio",
            Self::V_timeout => "timeout",
            Self::V_service_error => "service-error",
        }
    }
}
