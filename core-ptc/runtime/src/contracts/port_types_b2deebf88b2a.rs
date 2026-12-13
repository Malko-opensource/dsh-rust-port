#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_Transport {
    #[serde(rename = "streamable-http")] V_streamable_http,
    #[serde(rename = "stdio")] V_stdio,
}
impl T_Transport {
    pub const ALL: &'static [Self] = &[Self::V_streamable_http, Self::V_stdio];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_streamable_http => "streamable-http",
            Self::V_stdio => "stdio",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AuthKind {
    #[serde(rename = "none")] V_none,
    #[serde(rename = "token")] V_token,
    #[serde(rename = "oauth")] V_oauth,
}
impl T_AuthKind {
    pub const ALL: &'static [Self] = &[Self::V_none, Self::V_token, Self::V_oauth];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_none => "none",
            Self::V_token => "token",
            Self::V_oauth => "oauth",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DraftProblem {
    #[serde(rename = "name-invalid")] V_name_invalid,
    #[serde(rename = "name-taken")] V_name_taken,
    #[serde(rename = "url-invalid")] V_url_invalid,
    #[serde(rename = "command-missing")] V_command_missing,
    #[serde(rename = "token-missing")] V_token_missing,
    #[serde(rename = "row-key-missing")] V_row_key_missing,
    #[serde(rename = "row-key-duplicate")] V_row_key_duplicate,
    #[serde(rename = "row-key-reserved")] V_row_key_reserved,
    #[serde(rename = "row-secret-missing")] V_row_secret_missing,
    #[serde(rename = "authorization-header")] V_authorization_header,
    #[serde(rename = "name-oauth")] V_name_oauth,
}
impl T_DraftProblem {
    pub const ALL: &'static [Self] = &[Self::V_name_invalid, Self::V_name_taken, Self::V_url_invalid, Self::V_command_missing, Self::V_token_missing, Self::V_row_key_missing, Self::V_row_key_duplicate, Self::V_row_key_reserved, Self::V_row_secret_missing, Self::V_authorization_header, Self::V_name_oauth];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_name_invalid => "name-invalid",
            Self::V_name_taken => "name-taken",
            Self::V_url_invalid => "url-invalid",
            Self::V_command_missing => "command-missing",
            Self::V_token_missing => "token-missing",
            Self::V_row_key_missing => "row-key-missing",
            Self::V_row_key_duplicate => "row-key-duplicate",
            Self::V_row_key_reserved => "row-key-reserved",
            Self::V_row_secret_missing => "row-secret-missing",
            Self::V_authorization_header => "authorization-header",
            Self::V_name_oauth => "name-oauth",
        }
    }
}
