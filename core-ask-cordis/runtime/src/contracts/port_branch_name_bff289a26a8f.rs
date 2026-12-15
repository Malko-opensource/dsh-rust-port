#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BranchNameProblem {
    #[serde(rename = "empty")] V_empty,
    #[serde(rename = "space")] V_space,
    #[serde(rename = "character")] V_character,
    #[serde(rename = "leading-dash")] V_leading_dash,
    #[serde(rename = "leading-slash")] V_leading_slash,
    #[serde(rename = "trailing-slash")] V_trailing_slash,
    #[serde(rename = "double-slash")] V_double_slash,
    #[serde(rename = "double-dot")] V_double_dot,
    #[serde(rename = "trailing-dot")] V_trailing_dot,
    #[serde(rename = "at")] V_at,
    #[serde(rename = "at-brace")] V_at_brace,
    #[serde(rename = "dot-segment")] V_dot_segment,
    #[serde(rename = "lock-segment")] V_lock_segment,
}
impl T_BranchNameProblem {
    pub const ALL: &'static [Self] = &[Self::V_empty, Self::V_space, Self::V_character, Self::V_leading_dash, Self::V_leading_slash, Self::V_trailing_slash, Self::V_double_slash, Self::V_double_dot, Self::V_trailing_dot, Self::V_at, Self::V_at_brace, Self::V_dot_segment, Self::V_lock_segment];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_empty => "empty",
            Self::V_space => "space",
            Self::V_character => "character",
            Self::V_leading_dash => "leading-dash",
            Self::V_leading_slash => "leading-slash",
            Self::V_trailing_slash => "trailing-slash",
            Self::V_double_slash => "double-slash",
            Self::V_double_dot => "double-dot",
            Self::V_trailing_dot => "trailing-dot",
            Self::V_at => "at",
            Self::V_at_brace => "at-brace",
            Self::V_dot_segment => "dot-segment",
            Self::V_lock_segment => "lock-segment",
        }
    }
}
