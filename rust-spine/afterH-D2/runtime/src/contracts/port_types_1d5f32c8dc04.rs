#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ConnectionInteractions {
    #[serde(rename = "answer")] V_answer,
    #[serde(rename = "none")] V_none,
}
impl T_ConnectionInteractions {
    pub const ALL: &'static [Self] = &[Self::V_answer, Self::V_none];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_answer => "answer",
            Self::V_none => "none",
        }
    }
}
