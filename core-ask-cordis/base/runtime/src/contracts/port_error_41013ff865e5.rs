#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_StorageErrorCode {
    #[serde(rename = "backend-not-found")] V_backend_not_found,
    #[serde(rename = "form-not-mounted")] V_form_not_mounted,
    #[serde(rename = "duplicate-backend")] V_duplicate_backend,
    #[serde(rename = "duplicate-mount")] V_duplicate_mount,
    #[serde(rename = "version-mismatch")] V_version_mismatch,
    #[serde(rename = "malformed-medium")] V_malformed_medium,
    #[serde(rename = "unknown-state")] V_unknown_state,
    #[serde(rename = "closed")] V_closed,
}
impl T_StorageErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_backend_not_found, Self::V_form_not_mounted, Self::V_duplicate_backend, Self::V_duplicate_mount, Self::V_version_mismatch, Self::V_malformed_medium, Self::V_unknown_state, Self::V_closed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_backend_not_found => "backend-not-found",
            Self::V_form_not_mounted => "form-not-mounted",
            Self::V_duplicate_backend => "duplicate-backend",
            Self::V_duplicate_mount => "duplicate-mount",
            Self::V_version_mismatch => "version-mismatch",
            Self::V_malformed_medium => "malformed-medium",
            Self::V_unknown_state => "unknown-state",
            Self::V_closed => "closed",
        }
    }
}
