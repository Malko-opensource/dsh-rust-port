#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_McpAuthorizationReason {
    #[serde(rename = "missing")] V_missing,
    #[serde(rename = "expired")] V_expired,
    #[serde(rename = "binding")] V_binding,
    #[serde(rename = "rejected")] V_rejected,
    #[serde(rename = "scope")] V_scope,
}
impl T_McpAuthorizationReason {
    pub const ALL: &'static [Self] = &[Self::V_missing, Self::V_expired, Self::V_binding, Self::V_rejected, Self::V_scope];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_missing => "missing",
            Self::V_expired => "expired",
            Self::V_binding => "binding",
            Self::V_rejected => "rejected",
            Self::V_scope => "scope",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_McpProbeStage {
    #[serde(rename = "connect")] V_connect,
    #[serde(rename = "list")] V_list,
}
impl T_McpProbeStage {
    pub const ALL: &'static [Self] = &[Self::V_connect, Self::V_list];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_connect => "connect",
            Self::V_list => "list",
        }
    }
}
