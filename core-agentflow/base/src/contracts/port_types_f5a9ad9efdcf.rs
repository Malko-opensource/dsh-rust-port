#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SubprocessTerminalSignal {
    #[serde(rename = "SIGINT")] V_SIGINT,
    #[serde(rename = "SIGTERM")] V_SIGTERM,
    #[serde(rename = "SIGKILL")] V_SIGKILL,
    #[serde(rename = "SIGTSTP")] V_SIGTSTP,
    #[serde(rename = "SIGHUP")] V_SIGHUP,
}
impl T_SubprocessTerminalSignal {
    pub const ALL: &'static [Self] = &[Self::V_SIGINT, Self::V_SIGTERM, Self::V_SIGKILL, Self::V_SIGTSTP, Self::V_SIGHUP];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SIGINT => "SIGINT",
            Self::V_SIGTERM => "SIGTERM",
            Self::V_SIGKILL => "SIGKILL",
            Self::V_SIGTSTP => "SIGTSTP",
            Self::V_SIGHUP => "SIGHUP",
        }
    }
}
