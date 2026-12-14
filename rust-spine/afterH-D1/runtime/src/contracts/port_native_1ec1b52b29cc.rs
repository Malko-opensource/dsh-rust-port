#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BrowserMethod {
    #[serde(rename = "navigate")] V_navigate,
    #[serde(rename = "tabs")] V_tabs,
    #[serde(rename = "screenshot")] V_screenshot,
    #[serde(rename = "act")] V_act,
    #[serde(rename = "observe")] V_observe,
    #[serde(rename = "extract")] V_extract,
}
impl T_BrowserMethod {
    pub const ALL: &'static [Self] = &[Self::V_navigate, Self::V_tabs, Self::V_screenshot, Self::V_act, Self::V_observe, Self::V_extract];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_navigate => "navigate",
            Self::V_tabs => "tabs",
            Self::V_screenshot => "screenshot",
            Self::V_act => "act",
            Self::V_observe => "observe",
            Self::V_extract => "extract",
        }
    }
}
