#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeWorktreeBlocker {
    #[serde(rename = "not-git")] V_not_git,
    #[serde(rename = "outside-writable-root")] V_outside_writable_root,
    #[serde(rename = "read-only")] V_read_only,
}
impl T_ForgeWorktreeBlocker {
    pub const ALL: &'static [Self] = &[Self::V_not_git, Self::V_outside_writable_root, Self::V_read_only];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_not_git => "not-git",
            Self::V_outside_writable_root => "outside-writable-root",
            Self::V_read_only => "read-only",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeWorktreeWaiting {
    #[serde(rename = "creation")] V_creation,
    #[serde(rename = "restoration")] V_restoration,
}
impl T_ForgeWorktreeWaiting {
    pub const ALL: &'static [Self] = &[Self::V_creation, Self::V_restoration];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_creation => "creation",
            Self::V_restoration => "restoration",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeDiffStatus {
    #[serde(rename = "added")] V_added,
    #[serde(rename = "deleted")] V_deleted,
    #[serde(rename = "modified")] V_modified,
    #[serde(rename = "renamed")] V_renamed,
}
impl T_ForgeDiffStatus {
    pub const ALL: &'static [Self] = &[Self::V_added, Self::V_deleted, Self::V_modified, Self::V_renamed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_added => "added",
            Self::V_deleted => "deleted",
            Self::V_modified => "modified",
            Self::V_renamed => "renamed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ForgeFileLayer {
    #[serde(rename = "interface")] V_interface,
    #[serde(rename = "implementation")] V_implementation,
    #[serde(rename = "test")] V_test,
}
impl T_ForgeFileLayer {
    pub const ALL: &'static [Self] = &[Self::V_interface, Self::V_implementation, Self::V_test];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_interface => "interface",
            Self::V_implementation => "implementation",
            Self::V_test => "test",
        }
    }
}
