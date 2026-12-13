#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ApprovalPolicy {
    #[serde(rename = "ask")] V_ask,
    #[serde(rename = "never")] V_never,
}
impl T_ApprovalPolicy {
    pub const ALL: &'static [Self] = &[Self::V_ask, Self::V_never];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_ask => "ask",
            Self::V_never => "never",
        }
    }
}
