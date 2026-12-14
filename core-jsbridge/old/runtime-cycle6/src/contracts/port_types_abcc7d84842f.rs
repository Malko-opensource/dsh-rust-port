#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FsErrorCode {
    #[serde(rename = "FS_NOT_FOUND")] V_FS_NOT_FOUND,
    #[serde(rename = "FS_NOT_DIRECTORY")] V_FS_NOT_DIRECTORY,
    #[serde(rename = "FS_NOT_TEXT")] V_FS_NOT_TEXT,
    #[serde(rename = "FS_NOT_REGULAR_FILE")] V_FS_NOT_REGULAR_FILE,
    #[serde(rename = "FS_TOO_LARGE")] V_FS_TOO_LARGE,
    #[serde(rename = "FS_PERMISSION_DENIED")] V_FS_PERMISSION_DENIED,
    #[serde(rename = "FS_SANDBOX_DENIED")] V_FS_SANDBOX_DENIED,
    #[serde(rename = "FS_IO_ERROR")] V_FS_IO_ERROR,
    #[serde(rename = "FS_STALE_VERSION")] V_FS_STALE_VERSION,
    #[serde(rename = "FS_NOT_OBSERVED")] V_FS_NOT_OBSERVED,
    #[serde(rename = "FS_AMBIGUOUS_EDIT")] V_FS_AMBIGUOUS_EDIT,
    #[serde(rename = "FS_EDIT_NOT_FOUND")] V_FS_EDIT_NOT_FOUND,
    #[serde(rename = "FS_ABORTED")] V_FS_ABORTED,
    #[serde(rename = "FS_PATCH_MISMATCH")] V_FS_PATCH_MISMATCH,
    #[serde(rename = "FS_SAME_TARGET")] V_FS_SAME_TARGET,
    #[serde(rename = "FS_ALREADY_EXISTS")] V_FS_ALREADY_EXISTS,
}
impl T_FsErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_FS_NOT_FOUND, Self::V_FS_NOT_DIRECTORY, Self::V_FS_NOT_TEXT, Self::V_FS_NOT_REGULAR_FILE, Self::V_FS_TOO_LARGE, Self::V_FS_PERMISSION_DENIED, Self::V_FS_SANDBOX_DENIED, Self::V_FS_IO_ERROR, Self::V_FS_STALE_VERSION, Self::V_FS_NOT_OBSERVED, Self::V_FS_AMBIGUOUS_EDIT, Self::V_FS_EDIT_NOT_FOUND, Self::V_FS_ABORTED, Self::V_FS_PATCH_MISMATCH, Self::V_FS_SAME_TARGET, Self::V_FS_ALREADY_EXISTS];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_FS_NOT_FOUND => "FS_NOT_FOUND",
            Self::V_FS_NOT_DIRECTORY => "FS_NOT_DIRECTORY",
            Self::V_FS_NOT_TEXT => "FS_NOT_TEXT",
            Self::V_FS_NOT_REGULAR_FILE => "FS_NOT_REGULAR_FILE",
            Self::V_FS_TOO_LARGE => "FS_TOO_LARGE",
            Self::V_FS_PERMISSION_DENIED => "FS_PERMISSION_DENIED",
            Self::V_FS_SANDBOX_DENIED => "FS_SANDBOX_DENIED",
            Self::V_FS_IO_ERROR => "FS_IO_ERROR",
            Self::V_FS_STALE_VERSION => "FS_STALE_VERSION",
            Self::V_FS_NOT_OBSERVED => "FS_NOT_OBSERVED",
            Self::V_FS_AMBIGUOUS_EDIT => "FS_AMBIGUOUS_EDIT",
            Self::V_FS_EDIT_NOT_FOUND => "FS_EDIT_NOT_FOUND",
            Self::V_FS_ABORTED => "FS_ABORTED",
            Self::V_FS_PATCH_MISMATCH => "FS_PATCH_MISMATCH",
            Self::V_FS_SAME_TARGET => "FS_SAME_TARGET",
            Self::V_FS_ALREADY_EXISTS => "FS_ALREADY_EXISTS",
        }
    }
}
