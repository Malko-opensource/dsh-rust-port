#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_JobSettleCause {
    #[serde(rename = "producer")] V_producer,
    #[serde(rename = "kill")] V_kill,
    #[serde(rename = "teardown")] V_teardown,
}
impl T_JobSettleCause {
    pub const ALL: &'static [Self] = &[Self::V_producer, Self::V_kill, Self::V_teardown];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_producer => "producer",
            Self::V_kill => "kill",
            Self::V_teardown => "teardown",
        }
    }
}
