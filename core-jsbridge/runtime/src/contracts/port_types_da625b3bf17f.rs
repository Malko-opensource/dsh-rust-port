#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MessageFeedbackRating {
    #[serde(rename = "positive")] V_positive,
    #[serde(rename = "negative")] V_negative,
}
impl T_MessageFeedbackRating {
    pub const ALL: &'static [Self] = &[Self::V_positive, Self::V_negative];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_positive => "positive",
            Self::V_negative => "negative",
        }
    }
}
