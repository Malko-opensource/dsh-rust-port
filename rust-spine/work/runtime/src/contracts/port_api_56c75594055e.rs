#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ImDeliveryMode {
    #[serde(rename = "steer")] V_steer,
    #[serde(rename = "followup")] V_followup,
    #[serde(rename = "inject")] V_inject,
}
impl T_ImDeliveryMode {
    pub const ALL: &'static [Self] = &[Self::V_steer, Self::V_followup, Self::V_inject];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_steer => "steer",
            Self::V_followup => "followup",
            Self::V_inject => "inject",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ImActivityChange {
    #[serde(rename = "start")] V_start,
    #[serde(rename = "delta")] V_delta,
    #[serde(rename = "tool")] V_tool,
    #[serde(rename = "end")] V_end,
}
impl T_ImActivityChange {
    pub const ALL: &'static [Self] = &[Self::V_start, Self::V_delta, Self::V_tool, Self::V_end];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_start => "start",
            Self::V_delta => "delta",
            Self::V_tool => "tool",
            Self::V_end => "end",
        }
    }
}
