#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FrameChannelCloseCause {
    #[serde(rename = "closed")] V_closed,
    #[serde(rename = "lost")] V_lost,
    #[serde(rename = "failed")] V_failed,
}
impl T_FrameChannelCloseCause {
    pub const ALL: &'static [Self] = &[Self::V_closed, Self::V_lost, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_closed => "closed",
            Self::V_lost => "lost",
            Self::V_failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FrameFailureSource {
    #[serde(rename = "producer")] V_producer,
    #[serde(rename = "presentation")] V_presentation,
}
impl T_FrameFailureSource {
    pub const ALL: &'static [Self] = &[Self::V_producer, Self::V_presentation];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_producer => "producer",
            Self::V_presentation => "presentation",
        }
    }
}
