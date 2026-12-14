#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CompletionDelivery {
    #[serde(rename = "quiet")] V_quiet,
    #[serde(rename = "wakeup")] V_wakeup,
}
impl T_CompletionDelivery {
    pub const ALL: &'static [Self] = &[Self::V_quiet, Self::V_wakeup];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_quiet => "quiet",
            Self::V_wakeup => "wakeup",
        }
    }
}
