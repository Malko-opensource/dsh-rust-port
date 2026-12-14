#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DeepSeekAuthKind {
    #[serde(rename = "api-key")] V_api_key,
    #[serde(rename = "account")] V_account,
}
impl T_DeepSeekAuthKind {
    pub const ALL: &'static [Self] = &[Self::V_api_key, Self::V_account];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_api_key => "api-key",
            Self::V_account => "account",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DeepSeekAuthBilling {
    #[serde(rename = "auto")] V_auto,
    #[serde(rename = "api-key")] V_api_key,
    #[serde(rename = "account")] V_account,
}
impl T_DeepSeekAuthBilling {
    pub const ALL: &'static [Self] = &[Self::V_auto, Self::V_api_key, Self::V_account];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_auto => "auto",
            Self::V_api_key => "api-key",
            Self::V_account => "account",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DeepSeekApiKeyHeader {
    #[serde(rename = "authorization")] V_authorization,
    #[serde(rename = "x-api-key")] V_x_api_key,
}
impl T_DeepSeekApiKeyHeader {
    pub const ALL: &'static [Self] = &[Self::V_authorization, Self::V_x_api_key];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_authorization => "authorization",
            Self::V_x_api_key => "x-api-key",
        }
    }
}
