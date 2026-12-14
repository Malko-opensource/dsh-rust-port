#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ClaudeCodePermissionMode {
    #[serde(rename = "dontAsk")] V_dontAsk,
    #[serde(rename = "acceptEdits")] V_acceptEdits,
    #[serde(rename = "auto")] V_auto,
    #[serde(rename = "plan")] V_plan,
    #[serde(rename = "bypassPermissions")] V_bypassPermissions,
}
impl T_ClaudeCodePermissionMode {
    pub const ALL: &'static [Self] = &[Self::V_dontAsk, Self::V_acceptEdits, Self::V_auto, Self::V_plan, Self::V_bypassPermissions];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_dontAsk => "dontAsk",
            Self::V_acceptEdits => "acceptEdits",
            Self::V_auto => "auto",
            Self::V_plan => "plan",
            Self::V_bypassPermissions => "bypassPermissions",
        }
    }
}
