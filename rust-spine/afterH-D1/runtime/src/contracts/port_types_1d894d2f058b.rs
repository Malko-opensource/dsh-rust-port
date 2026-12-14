#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AnonymousTranslationProvider {
    #[serde(rename = "google")] V_google,
    #[serde(rename = "bing")] V_bing,
}
impl T_AnonymousTranslationProvider {
    pub const ALL: &'static [Self] = &[Self::V_google, Self::V_bing];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_google => "google",
            Self::V_bing => "bing",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PaidTranslationProvider {
    #[serde(rename = "deepseek-account")] V_deepseek_account,
    #[serde(rename = "deepseek-official")] V_deepseek_official,
}
impl T_PaidTranslationProvider {
    pub const ALL: &'static [Self] = &[Self::V_deepseek_account, Self::V_deepseek_official];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_deepseek_account => "deepseek-account",
            Self::V_deepseek_official => "deepseek-official",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TranslationProvider {
    #[serde(rename = "google")] V_google,
    #[serde(rename = "bing")] V_bing,
    #[serde(rename = "deepseek-account")] V_deepseek_account,
    #[serde(rename = "deepseek-official")] V_deepseek_official,
}
impl T_TranslationProvider {
    pub const ALL: &'static [Self] = &[Self::V_google, Self::V_bing, Self::V_deepseek_account, Self::V_deepseek_official];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_google => "google",
            Self::V_bing => "bing",
            Self::V_deepseek_account => "deepseek-account",
            Self::V_deepseek_official => "deepseek-official",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TranslationErrorCode {
    #[serde(rename = "TRANSLATION_TEXT_LIMIT")] V_TRANSLATION_TEXT_LIMIT,
    #[serde(rename = "TRANSLATION_HTTP_ERROR")] V_TRANSLATION_HTTP_ERROR,
    #[serde(rename = "TRANSLATION_INVALID_RESPONSE")] V_TRANSLATION_INVALID_RESPONSE,
    #[serde(rename = "TRANSLATION_RESPONSE_LIMIT")] V_TRANSLATION_RESPONSE_LIMIT,
    #[serde(rename = "TRANSLATION_REQUEST_FAILED")] V_TRANSLATION_REQUEST_FAILED,
    #[serde(rename = "TRANSLATION_TIMEOUT")] V_TRANSLATION_TIMEOUT,
    #[serde(rename = "TRANSLATION_SESSION_REQUIRED")] V_TRANSLATION_SESSION_REQUIRED,
    #[serde(rename = "TRANSLATION_SESSION_INACTIVE")] V_TRANSLATION_SESSION_INACTIVE,
    #[serde(rename = "TRANSLATION_STORAGE_ERROR")] V_TRANSLATION_STORAGE_ERROR,
    #[serde(rename = "TRANSLATION_UNAVAILABLE")] V_TRANSLATION_UNAVAILABLE,
}
impl T_TranslationErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_TRANSLATION_TEXT_LIMIT, Self::V_TRANSLATION_HTTP_ERROR, Self::V_TRANSLATION_INVALID_RESPONSE, Self::V_TRANSLATION_RESPONSE_LIMIT, Self::V_TRANSLATION_REQUEST_FAILED, Self::V_TRANSLATION_TIMEOUT, Self::V_TRANSLATION_SESSION_REQUIRED, Self::V_TRANSLATION_SESSION_INACTIVE, Self::V_TRANSLATION_STORAGE_ERROR, Self::V_TRANSLATION_UNAVAILABLE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_TRANSLATION_TEXT_LIMIT => "TRANSLATION_TEXT_LIMIT",
            Self::V_TRANSLATION_HTTP_ERROR => "TRANSLATION_HTTP_ERROR",
            Self::V_TRANSLATION_INVALID_RESPONSE => "TRANSLATION_INVALID_RESPONSE",
            Self::V_TRANSLATION_RESPONSE_LIMIT => "TRANSLATION_RESPONSE_LIMIT",
            Self::V_TRANSLATION_REQUEST_FAILED => "TRANSLATION_REQUEST_FAILED",
            Self::V_TRANSLATION_TIMEOUT => "TRANSLATION_TIMEOUT",
            Self::V_TRANSLATION_SESSION_REQUIRED => "TRANSLATION_SESSION_REQUIRED",
            Self::V_TRANSLATION_SESSION_INACTIVE => "TRANSLATION_SESSION_INACTIVE",
            Self::V_TRANSLATION_STORAGE_ERROR => "TRANSLATION_STORAGE_ERROR",
            Self::V_TRANSLATION_UNAVAILABLE => "TRANSLATION_UNAVAILABLE",
        }
    }
}
