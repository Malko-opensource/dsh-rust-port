#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CrashReportSource {
    #[serde(rename = "host")] V_host,
    #[serde(rename = "web-boot")] V_web_boot,
    #[serde(rename = "renderer")] V_renderer,
    #[serde(rename = "main")] V_main,
}
impl T_CrashReportSource {
    pub const ALL: &'static [Self] = &[Self::V_host, Self::V_web_boot, Self::V_renderer, Self::V_main];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_host => "host",
            Self::V_web_boot => "web-boot",
            Self::V_renderer => "renderer",
            Self::V_main => "main",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CrashReportPhase {
    #[serde(rename = "startup")] V_startup,
    #[serde(rename = "running")] V_running,
}
impl T_CrashReportPhase {
    pub const ALL: &'static [Self] = &[Self::V_startup, Self::V_running];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_startup => "startup",
            Self::V_running => "running",
        }
    }
}
