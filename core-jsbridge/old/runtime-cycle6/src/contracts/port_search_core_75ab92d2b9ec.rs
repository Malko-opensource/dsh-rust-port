#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SearchErrorCode {
    #[serde(rename = "SEARCH_INVALID_PATTERN")] V_SEARCH_INVALID_PATTERN,
    #[serde(rename = "SEARCH_FAILED")] V_SEARCH_FAILED,
    #[serde(rename = "SEARCH_RAW_OUTPUT_OVERFLOW")] V_SEARCH_RAW_OUTPUT_OVERFLOW,
    #[serde(rename = "SEARCH_ABORTED")] V_SEARCH_ABORTED,
}
impl T_SearchErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SEARCH_INVALID_PATTERN, Self::V_SEARCH_FAILED, Self::V_SEARCH_RAW_OUTPUT_OVERFLOW, Self::V_SEARCH_ABORTED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SEARCH_INVALID_PATTERN => "SEARCH_INVALID_PATTERN",
            Self::V_SEARCH_FAILED => "SEARCH_FAILED",
            Self::V_SEARCH_RAW_OUTPUT_OVERFLOW => "SEARCH_RAW_OUTPUT_OVERFLOW",
            Self::V_SEARCH_ABORTED => "SEARCH_ABORTED",
        }
    }
}
