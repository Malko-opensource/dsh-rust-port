#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MergedDecision {
    #[serde(rename = "allow")] V_allow,
    #[serde(rename = "ask")] V_ask,
    #[serde(rename = "deny")] V_deny,
    #[serde(rename = "none")] V_none,
}
impl T_MergedDecision {
    pub const ALL: &'static [Self] = &[Self::V_allow, Self::V_ask, Self::V_deny, Self::V_none];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_allow => "allow",
            Self::V_ask => "ask",
            Self::V_deny => "deny",
            Self::V_none => "none",
        }
    }
}
