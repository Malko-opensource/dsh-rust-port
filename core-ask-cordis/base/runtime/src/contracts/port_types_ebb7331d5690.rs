#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SynthesisUnavailableReason {
    #[serde(rename = "sign-in-required")] V_sign_in_required,
}
impl T_SynthesisUnavailableReason {
    pub const ALL: &'static [Self] = &[Self::V_sign_in_required];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sign_in_required => "sign-in-required",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SynthesisFailureCode {
    #[serde(rename = "sign-in-required")] V_sign_in_required,
    #[serde(rename = "api-key-invalid")] V_api_key_invalid,
    #[serde(rename = "rate-limited")] V_rate_limited,
    #[serde(rename = "quota-exceeded")] V_quota_exceeded,
    #[serde(rename = "service-unavailable")] V_service_unavailable,
    #[serde(rename = "text-rejected")] V_text_rejected,
    #[serde(rename = "timeout")] V_timeout,
    #[serde(rename = "service-error")] V_service_error,
}
impl T_SynthesisFailureCode {
    pub const ALL: &'static [Self] = &[Self::V_sign_in_required, Self::V_api_key_invalid, Self::V_rate_limited, Self::V_quota_exceeded, Self::V_service_unavailable, Self::V_text_rejected, Self::V_timeout, Self::V_service_error];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sign_in_required => "sign-in-required",
            Self::V_api_key_invalid => "api-key-invalid",
            Self::V_rate_limited => "rate-limited",
            Self::V_quota_exceeded => "quota-exceeded",
            Self::V_service_unavailable => "service-unavailable",
            Self::V_text_rejected => "text-rejected",
            Self::V_timeout => "timeout",
            Self::V_service_error => "service-error",
        }
    }
}
