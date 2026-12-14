#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_JournalMode {
    #[serde(rename = "wal")] V_wal,
    #[serde(rename = "delete")] V_delete,
    #[serde(rename = "truncate")] V_truncate,
    #[serde(rename = "persist")] V_persist,
}
impl T_JournalMode {
    pub const ALL: &'static [Self] = &[Self::V_wal, Self::V_delete, Self::V_truncate, Self::V_persist];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_wal => "wal",
            Self::V_delete => "delete",
            Self::V_truncate => "truncate",
            Self::V_persist => "persist",
        }
    }
}
