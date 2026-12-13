#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_UserQuestionState {
    #[serde(rename = "open")] V_open,
    #[serde(rename = "continued")] V_continued,
}
impl T_UserQuestionState {
    pub const ALL: &'static [Self] = &[Self::V_open, Self::V_continued];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_open => "open",
            Self::V_continued => "continued",
        }
    }
}
