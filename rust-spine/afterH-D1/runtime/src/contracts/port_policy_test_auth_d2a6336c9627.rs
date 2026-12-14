#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DesktopPolicyLoginResult {
    #[serde(rename = "returned")] V_returned,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "failed")] V_failed,
}
impl T_DesktopPolicyLoginResult {
    pub const ALL: &'static [Self] = &[Self::V_returned, Self::V_cancelled, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_returned => "returned",
            Self::V_cancelled => "cancelled",
            Self::V_failed => "failed",
        }
    }
}
