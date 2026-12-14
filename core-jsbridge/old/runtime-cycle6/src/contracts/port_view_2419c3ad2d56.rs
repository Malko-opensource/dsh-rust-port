#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_JobStatus {
    #[serde(rename = "running")] V_running,
    #[serde(rename = "stopping")] V_stopping,
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "killed")] V_killed,
    #[serde(rename = "failed")] V_failed,
}
impl T_JobStatus {
    pub const ALL: &'static [Self] = &[Self::V_running, Self::V_stopping, Self::V_completed, Self::V_killed, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_running => "running",
            Self::V_stopping => "stopping",
            Self::V_completed => "completed",
            Self::V_killed => "killed",
            Self::V_failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_JobChannel {
    #[serde(rename = "stdout")] V_stdout,
    #[serde(rename = "stderr")] V_stderr,
    #[serde(rename = "log")] V_log,
}
impl T_JobChannel {
    pub const ALL: &'static [Self] = &[Self::V_stdout, Self::V_stderr, Self::V_log];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_stdout => "stdout",
            Self::V_stderr => "stderr",
            Self::V_log => "log",
        }
    }
}
