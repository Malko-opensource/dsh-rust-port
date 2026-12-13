#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ToolCallKind {
    #[serde(rename = "read")] V_read,
    #[serde(rename = "edit")] V_edit,
    #[serde(rename = "delete")] V_delete,
    #[serde(rename = "move")] V_move,
    #[serde(rename = "search")] V_search,
    #[serde(rename = "execute")] V_execute,
    #[serde(rename = "fetch")] V_fetch,
    #[serde(rename = "other")] V_other,
}
impl T_ToolCallKind {
    pub const ALL: &'static [Self] = &[Self::V_read, Self::V_edit, Self::V_delete, Self::V_move, Self::V_search, Self::V_execute, Self::V_fetch, Self::V_other];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_read => "read",
            Self::V_edit => "edit",
            Self::V_delete => "delete",
            Self::V_move => "move",
            Self::V_search => "search",
            Self::V_execute => "execute",
            Self::V_fetch => "fetch",
            Self::V_other => "other",
        }
    }
}
