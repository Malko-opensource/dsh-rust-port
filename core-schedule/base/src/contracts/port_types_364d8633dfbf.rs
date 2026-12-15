#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DeepseekChatImportFailureReason {
    #[serde(rename = "too-large")] V_too_large,
    #[serde(rename = "unreadable-archive")] V_unreadable_archive,
    #[serde(rename = "missing-manifest")] V_missing_manifest,
    #[serde(rename = "missing-index")] V_missing_index,
    #[serde(rename = "unsupported-version")] V_unsupported_version,
    #[serde(rename = "no-conversations")] V_no_conversations,
    #[serde(rename = "workspace-not-found")] V_workspace_not_found,
    #[serde(rename = "busy")] V_busy,
}
impl T_DeepseekChatImportFailureReason {
    pub const ALL: &'static [Self] = &[Self::V_too_large, Self::V_unreadable_archive, Self::V_missing_manifest, Self::V_missing_index, Self::V_unsupported_version, Self::V_no_conversations, Self::V_workspace_not_found, Self::V_busy];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_too_large => "too-large",
            Self::V_unreadable_archive => "unreadable-archive",
            Self::V_missing_manifest => "missing-manifest",
            Self::V_missing_index => "missing-index",
            Self::V_unsupported_version => "unsupported-version",
            Self::V_no_conversations => "no-conversations",
            Self::V_workspace_not_found => "workspace-not-found",
            Self::V_busy => "busy",
        }
    }
}
