#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_InboxTarget {
    #[serde(rename = "next-turn")] V_next_turn,
    #[serde(rename = "next-step")] V_next_step,
}
impl T_InboxTarget {
    pub const ALL: &'static [Self] = &[Self::V_next_turn, Self::V_next_step];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_next_turn => "next-turn",
            Self::V_next_step => "next-step",
        }
    }
}
