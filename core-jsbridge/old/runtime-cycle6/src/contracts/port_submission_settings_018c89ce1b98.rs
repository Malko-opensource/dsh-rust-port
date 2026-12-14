#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BusyEnterBehavior {
    #[serde(rename = "queue")] V_queue,
    #[serde(rename = "steer")] V_steer,
}
impl T_BusyEnterBehavior {
    pub const ALL: &'static [Self] = &[Self::V_queue, Self::V_steer];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_queue => "queue",
            Self::V_steer => "steer",
        }
    }
}
