#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_McpAccountKind {
    #[serde(rename = "connect")] V_connect,
    #[serde(rename = "sign-out")] V_sign_out,
    #[serde(rename = "retry")] V_retry,
}
impl T_McpAccountKind {
    pub const ALL: &'static [Self] = &[Self::V_connect, Self::V_sign_out, Self::V_retry];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_connect => "connect",
            Self::V_sign_out => "sign-out",
            Self::V_retry => "retry",
        }
    }
}
