#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CordisInspectPlatform {
    #[serde(rename = "host")] V_host,
    #[serde(rename = "client")] V_client,
}
impl T_CordisInspectPlatform {
    pub const ALL: &'static [Self] = &[Self::V_host, Self::V_client];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_host => "host",
            Self::V_client => "client",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CordisDynamicRunMode {
    #[serde(rename = "run")] V_run,
    #[serde(rename = "update")] V_update,
}
impl T_CordisDynamicRunMode {
    pub const ALL: &'static [Self] = &[Self::V_run, Self::V_update];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_run => "run",
            Self::V_update => "update",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RequestRunOutcome {
    #[serde(rename = "approved")] V_approved,
    #[serde(rename = "completed")] V_completed,
    #[serde(rename = "rejected")] V_rejected,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "failed")] V_failed,
}
impl T_RequestRunOutcome {
    pub const ALL: &'static [Self] = &[Self::V_approved, Self::V_completed, Self::V_rejected, Self::V_cancelled, Self::V_failed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_approved => "approved",
            Self::V_completed => "completed",
            Self::V_rejected => "rejected",
            Self::V_cancelled => "cancelled",
            Self::V_failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CordisRunStatus {
    #[serde(rename = "awaiting-approval")] V_awaiting_approval,
    #[serde(rename = "starting-host")] V_starting_host,
    #[serde(rename = "client-pending")] V_client_pending,
    #[serde(rename = "running")] V_running,
    #[serde(rename = "waiting")] V_waiting,
    #[serde(rename = "rejected")] V_rejected,
    #[serde(rename = "failed")] V_failed,
    #[serde(rename = "cancelled")] V_cancelled,
    #[serde(rename = "stopped")] V_stopped,
}
impl T_CordisRunStatus {
    pub const ALL: &'static [Self] = &[Self::V_awaiting_approval, Self::V_starting_host, Self::V_client_pending, Self::V_running, Self::V_waiting, Self::V_rejected, Self::V_failed, Self::V_cancelled, Self::V_stopped];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_awaiting_approval => "awaiting-approval",
            Self::V_starting_host => "starting-host",
            Self::V_client_pending => "client-pending",
            Self::V_running => "running",
            Self::V_waiting => "waiting",
            Self::V_rejected => "rejected",
            Self::V_failed => "failed",
            Self::V_cancelled => "cancelled",
            Self::V_stopped => "stopped",
        }
    }
}
