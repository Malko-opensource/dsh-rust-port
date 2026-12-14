#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CreateWorktreePhase {
    #[serde(rename = "fetch")] V_fetch,
    #[serde(rename = "prepare")] V_prepare,
    #[serde(rename = "checkout")] V_checkout,
}
impl T_CreateWorktreePhase {
    pub const ALL: &'static [Self] = &[Self::V_fetch, Self::V_prepare, Self::V_checkout];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_fetch => "fetch",
            Self::V_prepare => "prepare",
            Self::V_checkout => "checkout",
        }
    }
}
