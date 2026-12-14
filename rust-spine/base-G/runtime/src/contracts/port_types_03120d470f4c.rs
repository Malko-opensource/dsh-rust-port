#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ActionCardFence {
    #[serde(rename = "action-card")] V_action_card,
}
impl T_ActionCardFence {
    pub const ALL: &'static [Self] = &[Self::V_action_card];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_action_card => "action-card",
        }
    }
}
