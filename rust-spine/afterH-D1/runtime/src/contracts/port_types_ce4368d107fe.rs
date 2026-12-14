#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AuthorizationStatus {
    #[serde(rename = "authorized")] V_authorized,
    #[serde(rename = "cancelled")] V_cancelled,
}
impl T_AuthorizationStatus {
    pub const ALL: &'static [Self] = &[Self::V_authorized, Self::V_cancelled];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_authorized => "authorized",
            Self::V_cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AuthorizationSettlement {
    #[serde(rename = "authorized")] V_authorized,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "failed")] V_failed,
}
impl T_AuthorizationSettlement {
    pub const ALL: &'static [Self] = &[Self::V_authorized, Self::V_cancelled, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_authorized => "authorized",
            Self::V_cancelled => "cancelled",
            Self::V_failed => "failed",
        }
    }
}
