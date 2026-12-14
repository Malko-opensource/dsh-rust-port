#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionPendingInput {
    #[serde(rename = "approval")] V_approval,
    #[serde(rename = "question")] V_question,
    #[serde(rename = "other")] V_other,
}
impl T_SessionPendingInput {
    pub const ALL: &'static [Self] = &[Self::V_approval, Self::V_question, Self::V_other];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_approval => "approval",
            Self::V_question => "question",
            Self::V_other => "other",
        }
    }
}
