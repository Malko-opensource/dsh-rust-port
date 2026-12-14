#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionTelemetryCapture {
    #[serde(rename = "live")] V_live,
    #[serde(rename = "on-demand")] V_on_demand,
}
impl T_SessionTelemetryCapture {
    pub const ALL: &'static [Self] = &[Self::V_live, Self::V_on_demand];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_live => "live",
            Self::V_on_demand => "on-demand",
        }
    }
}
