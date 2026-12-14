#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionLogRecordFormat {
    #[serde(rename = "per-event")] V_per_event,
    #[serde(rename = "per-batch")] V_per_batch,
}
impl T_SessionLogRecordFormat {
    pub const ALL: &'static [Self] = &[Self::V_per_event, Self::V_per_batch];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_per_event => "per-event",
            Self::V_per_batch => "per-batch",
        }
    }
}
