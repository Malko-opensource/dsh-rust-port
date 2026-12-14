#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ConnectorAccountPhase {
    #[serde(rename = "checking")] V_checking,
    #[serde(rename = "connecting")] V_connecting,
    #[serde(rename = "connected")] V_connected,
    #[serde(rename = "disconnected")] V_disconnected,
    #[serde(rename = "unavailable")] V_unavailable,
}
impl T_ConnectorAccountPhase {
    pub const ALL: &'static [Self] = &[Self::V_checking, Self::V_connecting, Self::V_connected, Self::V_disconnected, Self::V_unavailable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_checking => "checking",
            Self::V_connecting => "connecting",
            Self::V_connected => "connected",
            Self::V_disconnected => "disconnected",
            Self::V_unavailable => "unavailable",
        }
    }
}
