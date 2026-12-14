#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MissingReason {
    #[serde(rename = "unavailable")] V_unavailable,
    #[serde(rename = "invalid-value")] V_invalid_value,
    #[serde(rename = "query-failed")] V_query_failed,
    #[serde(rename = "timeout")] V_timeout,
    #[serde(rename = "output-limit")] V_output_limit,
    #[serde(rename = "unsupported")] V_unsupported,
}
impl T_MissingReason {
    pub const ALL: &'static [Self] = &[Self::V_unavailable, Self::V_invalid_value, Self::V_query_failed, Self::V_timeout, Self::V_output_limit, Self::V_unsupported];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_unavailable => "unavailable",
            Self::V_invalid_value => "invalid-value",
            Self::V_query_failed => "query-failed",
            Self::V_timeout => "timeout",
            Self::V_output_limit => "output-limit",
            Self::V_unsupported => "unsupported",
        }
    }
}
