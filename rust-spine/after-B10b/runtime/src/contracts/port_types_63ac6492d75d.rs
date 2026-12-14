#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_HookDialect {
    #[serde(rename = "claude-code")] V_claude_code,
    #[serde(rename = "codex")] V_codex,
}
impl T_HookDialect {
    pub const ALL: &'static [Self] = &[Self::V_claude_code, Self::V_codex];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_claude_code => "claude-code",
            Self::V_codex => "codex",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MatcherMode {
    #[serde(rename = "claude-code")] V_claude_code,
    #[serde(rename = "codex")] V_codex,
}
impl T_MatcherMode {
    pub const ALL: &'static [Self] = &[Self::V_claude_code, Self::V_codex];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_claude_code => "claude-code",
            Self::V_codex => "codex",
        }
    }
}
