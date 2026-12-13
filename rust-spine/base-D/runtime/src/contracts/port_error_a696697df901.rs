#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WorkingDirectoryErrorCode {
    #[serde(rename = "WORKING_DIRECTORY_INVALID")] V_WORKING_DIRECTORY_INVALID,
    #[serde(rename = "WORKING_DIRECTORY_NOT_FOUND")] V_WORKING_DIRECTORY_NOT_FOUND,
    #[serde(rename = "WORKING_DIRECTORY_UNAVAILABLE")] V_WORKING_DIRECTORY_UNAVAILABLE,
}
impl T_WorkingDirectoryErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_WORKING_DIRECTORY_INVALID, Self::V_WORKING_DIRECTORY_NOT_FOUND, Self::V_WORKING_DIRECTORY_UNAVAILABLE];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_WORKING_DIRECTORY_INVALID => "WORKING_DIRECTORY_INVALID",
            Self::V_WORKING_DIRECTORY_NOT_FOUND => "WORKING_DIRECTORY_NOT_FOUND",
            Self::V_WORKING_DIRECTORY_UNAVAILABLE => "WORKING_DIRECTORY_UNAVAILABLE",
        }
    }
}
