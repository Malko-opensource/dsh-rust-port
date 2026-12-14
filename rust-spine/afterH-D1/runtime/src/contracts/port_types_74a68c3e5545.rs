#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_GoalPhase {
    #[serde(rename = "active")] V_active,
    #[serde(rename = "paused")] V_paused,
    #[serde(rename = "blocked")] V_blocked,
    #[serde(rename = "complete")] V_complete,
}
impl T_GoalPhase {
    pub const ALL: &'static [Self] = &[Self::V_active, Self::V_paused, Self::V_blocked, Self::V_complete];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_active => "active",
            Self::V_paused => "paused",
            Self::V_blocked => "blocked",
            Self::V_complete => "complete",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_GoalActivation {
    #[serde(rename = "armed")] V_armed,
    #[serde(rename = "disarmed")] V_disarmed,
}
impl T_GoalActivation {
    pub const ALL: &'static [Self] = &[Self::V_armed, Self::V_disarmed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_armed => "armed",
            Self::V_disarmed => "disarmed",
        }
    }
}
