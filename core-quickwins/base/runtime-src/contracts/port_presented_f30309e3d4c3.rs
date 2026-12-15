#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PresentedAction {
    #[serde(rename = "open")] V_open,
    #[serde(rename = "reveal")] V_reveal,
}
impl T_PresentedAction {
    pub const ALL: &'static [Self] = &[Self::V_open, Self::V_reveal];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_open => "open",
            Self::V_reveal => "reveal",
        }
    }
}
