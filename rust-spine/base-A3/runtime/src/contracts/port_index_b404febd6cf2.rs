#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DirectoryPickerErrorCode {
    #[serde(rename = "directory-unreadable")] V_directory_unreadable,
    #[serde(rename = "directory-exists")] V_directory_exists,
    #[serde(rename = "directory-create-failed")] V_directory_create_failed,
}
impl T_DirectoryPickerErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_directory_unreadable, Self::V_directory_exists, Self::V_directory_create_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_directory_unreadable => "directory-unreadable",
            Self::V_directory_exists => "directory-exists",
            Self::V_directory_create_failed => "directory-create-failed",
        }
    }
}
