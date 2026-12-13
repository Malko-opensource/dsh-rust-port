#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CreationSlot {
    #[serde(rename = "sidebar-right")] V_sidebar_right,
    #[serde(rename = "page")] V_page,
    #[serde(rename = "sidebar-left")] V_sidebar_left,
}
impl T_CreationSlot {
    pub const ALL: &'static [Self] = &[Self::V_sidebar_right, Self::V_page, Self::V_sidebar_left];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sidebar_right => "sidebar-right",
            Self::V_page => "page",
            Self::V_sidebar_left => "sidebar-left",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PagePhase {
    #[serde(rename = "creating")] V_creating,
    #[serde(rename = "installing")] V_installing,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "installed")] V_installed,
    #[serde(rename = "kept")] V_kept,
    #[serde(rename = "removed")] V_removed,
    #[serde(rename = "failed")] V_failed,
    #[serde(rename = "interrupted")] V_interrupted,
    #[serde(rename = "unconfirmed")] V_unconfirmed,
}
impl T_PagePhase {
    pub const ALL: &'static [Self] = &[Self::V_creating, Self::V_installing, Self::V_cancelled, Self::V_installed, Self::V_kept, Self::V_removed, Self::V_failed, Self::V_interrupted, Self::V_unconfirmed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_creating => "creating",
            Self::V_installing => "installing",
            Self::V_cancelled => "cancelled",
            Self::V_installed => "installed",
            Self::V_kept => "kept",
            Self::V_removed => "removed",
            Self::V_failed => "failed",
            Self::V_interrupted => "interrupted",
            Self::V_unconfirmed => "unconfirmed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PageVerb {
    #[serde(rename = "create")] V_create,
    #[serde(rename = "undo")] V_undo,
    #[serde(rename = "cancel")] V_cancel,
    #[serde(rename = "restore")] V_restore,
}
impl T_PageVerb {
    pub const ALL: &'static [Self] = &[Self::V_create, Self::V_undo, Self::V_cancel, Self::V_restore];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_create => "create",
            Self::V_undo => "undo",
            Self::V_cancel => "cancel",
            Self::V_restore => "restore",
        }
    }
}
