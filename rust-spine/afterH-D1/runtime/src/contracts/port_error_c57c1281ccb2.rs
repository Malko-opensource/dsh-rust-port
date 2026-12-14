#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BrowserSessionErrorCode {
    #[serde(rename = "BROWSER_FOREIGN_SESSION")] V_BROWSER_FOREIGN_SESSION,
    #[serde(rename = "BROWSER_LOCKED")] V_BROWSER_LOCKED,
    #[serde(rename = "BROWSER_OWNER_NOT_LIVE")] V_BROWSER_OWNER_NOT_LIVE,
    #[serde(rename = "BROWSER_CLOSED")] V_BROWSER_CLOSED,
    #[serde(rename = "BROWSER_CLEANUP_FAILED")] V_BROWSER_CLEANUP_FAILED,
}
impl T_BrowserSessionErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_BROWSER_FOREIGN_SESSION, Self::V_BROWSER_LOCKED, Self::V_BROWSER_OWNER_NOT_LIVE, Self::V_BROWSER_CLOSED, Self::V_BROWSER_CLEANUP_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_BROWSER_FOREIGN_SESSION => "BROWSER_FOREIGN_SESSION",
            Self::V_BROWSER_LOCKED => "BROWSER_LOCKED",
            Self::V_BROWSER_OWNER_NOT_LIVE => "BROWSER_OWNER_NOT_LIVE",
            Self::V_BROWSER_CLOSED => "BROWSER_CLOSED",
            Self::V_BROWSER_CLEANUP_FAILED => "BROWSER_CLEANUP_FAILED",
        }
    }
}
