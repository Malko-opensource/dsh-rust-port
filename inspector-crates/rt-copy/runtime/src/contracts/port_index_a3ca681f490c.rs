#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CompactionTrigger {
    #[serde(rename = "pressure")] V_pressure,
    #[serde(rename = "context-overflow")] V_context_overflow,
}
impl T_CompactionTrigger {
    pub const ALL: &'static [Self] = &[Self::V_pressure, Self::V_context_overflow];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pressure => "pressure",
            Self::V_context_overflow => "context-overflow",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ManualCompactionErrorCode {
    #[serde(rename = "busy")] V_busy,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "changed")] V_changed,
    #[serde(rename = "summary")] V_summary,
    #[serde(rename = "commit")] V_commit,
    #[serde(rename = "persistence")] V_persistence,
}
impl T_ManualCompactionErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_busy, Self::V_cancelled, Self::V_changed, Self::V_summary, Self::V_commit, Self::V_persistence];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_busy => "busy",
            Self::V_cancelled => "cancelled",
            Self::V_changed => "changed",
            Self::V_summary => "summary",
            Self::V_commit => "commit",
            Self::V_persistence => "persistence",
        }
    }
}
